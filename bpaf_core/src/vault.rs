//! Share state between parsers in the currently executed `OptionParser`
//!
//! The vault stores typed values while an
//! [`OptionParser`](crate::OptionParser) runs. It works like a global static
//! variable, but the state lives in the current parser run, starts empty on
//! each run and gets dropped once parser finishes.
//!
//! [`Parser::vault`] wraps a parser and runs a closure after the inner parser
//! succeeds. The closure receives a mutable [`Storage`] and the value produced
//! by the inner parser, then returns a [`Result`] with the value the wrapped
//! parser produces. Returning `Err` reports a parsing error.
//!
//! Vault stores values in a strictly typed way: each `Key` is associated with
//! a type, vault can store values of many types.
//!
//! Create keys with the [`key!`] macro:
//!
//! ```
//! use bpaf::*;
//!
//! key!(Counter: u32);
//! ```
//!
//! [`Storage`] provides [`get`](Storage::get), [`get_mut`](Storage::get_mut),
//! [`set`](Storage::set) and [`remove`](Storage::remove):
//!
//! ```
//! use bpaf::*;
//! use bpaf::vault::Storage;
//!
//! key!(Counter: u32);
//!
//! let mut storage = Storage::default();
//! assert_eq!(storage.get::<Counter>(), None);
//! assert_eq!(storage.set::<Counter>(10), None);
//! *storage.get_mut::<Counter>().unwrap() += 5;
//! assert_eq!(storage.get::<Counter>(), Some(&15));
//! assert_eq!(storage.remove::<Counter>(), Some(15));
//! ```
//!
//! Parsers share state by storing values in one [`Parser::vault`] closure and
//! reading them in another:
//!
//! ```
//! use bpaf::*;
//! use bpaf::vault::Storage;
//!
//! key!(Limit: u32);
//!
//! fn set_limit(storage: &mut Storage, limit: u32) -> Result<u32, &'static str> {
//!     storage.set::<Limit>(limit);
//!     Ok(limit)
//! }
//!
//! fn check_value(storage: &mut Storage, value: u32) -> Result<u32, &'static str> {
//!     let limit = storage.get::<Limit>().copied().unwrap_or(100);
//!     if value > limit {
//!         Err("value exceeds the limit")
//!     } else {
//!         Ok(value)
//!     }
//! }
//!
//! let limit = long("limit")
//!     .argument::<u32>("N")
//!     .fallback(100)
//!     .vault(set_limit);
//! let value = long("value")
//!     .argument::<u32>("N")
//!     .vault(check_value);
//! let parser = construct!(limit, value).to_options();
//!
//! assert_eq!(
//!     parser.run_inner("--limit 10 --value 5").unwrap(),
//!     (10, 5)
//! );
//! assert_eq!(parser.run_inner("--value 50").unwrap(), (100, 50));
//!
//! // lower the limit
//! let err = parser.run_inner("--limit 10 --value 50").unwrap_err().unwrap_stderr();
//! assert_eq!(err, "couldn't parse '50': value exceeds the limit\n");
//! ```

use std::{
    any::{Any, TypeId},
    collections::HashMap,
    ops::DerefMut,
};

use crate::{Ctx, Error, Parser, Problem, Visitor};

/// Parser that shares state between parsers through a [`Storage`]
///
/// Created with [`Parser::vault`]
pub struct Vault<I, F> {
    pub(crate) inner: I,
    pub(crate) op: F,
}

#[derive(Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
enum Kt {
    Ty(TypeId),
}

/// Storage for values shared between parsers during a single parser run
///
/// [`Parser::vault`] closures receive a mutable reference to this storage.
/// Values are stored and retrieved by [`Key`] type.
#[derive(Default)]
pub struct Storage {
    m: HashMap<Kt, Box<dyn Any>>,
}

/// Type-level key for a value stored in [`Storage`]
///
/// Use the key type with [`Storage::get`], [`Storage::get_mut`],
/// [`Storage::set`] and [`Storage::remove`].
pub trait Key: 'static {
    /// Type of the value stored under this key
    type Value;
}

impl Storage {
    /// Get a shared reference to the value stored under key `K`
    ///
    /// Returns `None` when no value is stored under the key.
    ///
    /// ```
    /// use bpaf::*;
    /// use bpaf::vault::Storage;
    ///
    /// key!(Counter: u32);
    ///
    /// let mut storage = Storage::default();
    /// storage.set::<Counter>(10);
    /// assert_eq!(storage.get::<Counter>(), Some(&10));
    /// ```
    pub fn get<K: Key>(&self) -> Option<&K::Value> {
        let key = Kt::Ty(TypeId::of::<K>());
        let v = self.m.get(&key)?;
        // technically we should do `Some(v.downcast_ref().unwrap()`
        // but we know that the type is equal
        v.downcast_ref()
    }

    /// Get a mutable reference to the value stored under key `K`
    ///
    /// Returns `None` when no value is stored under the key.
    ///
    /// ```
    /// use bpaf::*;
    /// use bpaf::vault::Storage;
    ///
    /// key!(Counter: u32);
    ///
    /// let mut storage = Storage::default();
    /// storage.set::<Counter>(10);
    /// *storage.get_mut::<Counter>().unwrap() += 1;
    /// assert_eq!(storage.get::<Counter>(), Some(&11));
    /// ```
    pub fn get_mut<K: Key>(&mut self) -> Option<&mut K::Value> {
        let key = Kt::Ty(TypeId::of::<K>());
        let v = self.m.get_mut(&key)?;
        // technically we should do `Some(v.downcast_ref().unwrap()`
        // but we know that the type is equal
        v.downcast_mut()
    }

    /// Store `value` under key `K`
    ///
    /// Returns the previous value when one was stored under the key.
    ///
    /// ```
    /// use bpaf::*;
    /// use bpaf::vault::Storage;
    ///
    /// key!(Counter: u32);
    ///
    /// let mut storage = Storage::default();
    /// assert_eq!(storage.set::<Counter>(10), None);
    /// assert_eq!(storage.set::<Counter>(20), Some(10));
    /// ```
    pub fn set<K: Key>(&mut self, value: K::Value) -> Option<K::Value> {
        let key = Kt::Ty(TypeId::of::<K>());
        let old = self.m.insert(key, Box::new(value))?;
        Some(*old.downcast().ok()?)
    }

    /// Remove and return the value stored under key `K`
    ///
    /// Returns `None` when no value is stored under the key.
    ///
    /// ```
    /// use bpaf::*;
    /// use bpaf::vault::Storage;
    ///
    /// key!(Counter: u32);
    ///
    /// let mut storage = Storage::default();
    /// storage.set::<Counter>(10);
    /// assert_eq!(storage.remove::<Counter>(), Some(10));
    /// assert_eq!(storage.get::<Counter>(), None);
    /// ```
    pub fn remove<K: Key>(&mut self) -> Option<K::Value> {
        let key = Kt::Ty(TypeId::of::<K>());
        let v = self.m.remove(&key)?;
        Some(*v.downcast().ok()?)
    }
}

impl<I: Parser, R: 'static, E: ToString + 'static, F> Parser for Vault<I, F>
where
    F: for<'v> Fn(&'v mut Storage, I::Output) -> Result<R, E>,
{
    type Output = R;

    async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<Self::Output, Error> {
        let t = self.inner.eval(ctx.clone()).await?;
        match (self.op)(ctx.shared.vault.borrow_mut().deref_mut(), t) {
            Ok(r) => Ok(r),
            Err(error) => Err(Error::Problem(
                ctx.leaf_cursor(),
                Problem::Parse {
                    value: ctx
                        .current_value
                        .borrow()
                        .as_ref()
                        .map(|v| v.to_string_lossy().into_owned()),
                    error: error.to_string(),
                },
            )),
        }
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        self.inner.visit(visitor);
    }
}

#[doc(inline)]
pub use crate::key;

/// Define a key type for a value stored in the [vault](crate::vault)
///
/// ```
/// use bpaf::*;
///
/// key!(Counter: u32);
///
/// let mut storage = vault::Storage::default();
/// storage.set::<Counter>(10);
/// assert_eq!(storage.get::<Counter>(), Some(&10));
/// ```
#[macro_export]
macro_rules! key {
    ($name:ident : $ty:ty) => {
        pub struct $name;
        impl $crate::vault::Key for $name {
            type Value = $ty;
        }
    };
}
