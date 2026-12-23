use std::{cell::Cell, ffi::OsStr, marker::PhantomData, rc::Rc, str::FromStr};

use crate::{
    Ctx, Metavar, Parser,
    complete::Completer,
    consumers::WithComplete,
    error::Error,
    macros::{derive_ref, example_cd},
    os_str::parse_os_str,
    traits::{Leaf, Visitor},
    visitors::{Item, PositionalItem},
};

#[doc = example_cd!("any")]
///
/// This `struct` is created by the [`any`] function.
pub struct Anything<T> {
    meta: Metavar,
    help: Option<&'static str>,
    join: Rc<Cell<Option<T>>>,
    check: Rc<dyn Fn(&OsStr) -> bool>,
}

impl<T> Anything<T> {
    /// Add a help message for this parser
    ///
    /// `bpaf` displays the message in the `--help` output.
    ///
    #[doc = example_cd!("any")]
    #[doc = derive_ref!("help")]
    pub fn help(mut self, help: &'static str) -> Self {
        self.help = Some(help);
        self
    }

    /// Add a shell completion function for the values produced by this parser
    ///
    #[doc = example_cd!("complete")]
    #[doc = derive_ref!("complete")]
    pub fn complete<C, F: Completer<C>>(self, completer: F) -> WithComplete<Anything<T>, F, C> {
        WithComplete {
            inner: self,
            ctr: completer,
            ctx: PhantomData,
        }
    }
}

/// Check function for [`any`]
///
/// Implemented for closures of the shape `Fn(&str) -> Option<T>` and
/// `Fn(&OsStr) -> Option<T>`. `bpaf` uses the first check that returns
/// `Some` and produces its output.
///
/// This trait is an internal implementation detail
pub trait AnyCheck<C, T> {
    #[doc(hidden)]
    fn into_boxed(self, h: Rc<Cell<Option<T>>>) -> Rc<dyn Fn(&OsStr) -> bool>;
}

impl<T, F> AnyCheck<&OsStr, T> for F
where
    T: 'static,
    F: Fn(&OsStr) -> Option<T> + 'static,
{
    fn into_boxed(self, h: Rc<Cell<Option<T>>>) -> Rc<dyn Fn(&OsStr) -> bool> {
        Rc::new(move |os: &OsStr| match self(os) {
            Some(v) => {
                h.set(Some(v));
                true
            }
            None => false,
        })
    }
}
impl<T, F> AnyCheck<&str, T> for F
where
    T: 'static,
    F: Fn(&str) -> Option<T> + 'static,
{
    fn into_boxed(self, h: Rc<Cell<Option<T>>>) -> Rc<dyn Fn(&OsStr) -> bool> {
        Rc::new(move |s: &OsStr| match s.to_str().and_then(&self) {
            Some(v) => {
                h.set(Some(v));
                true
            }
            None => false,
        })
    }
}

/// Parse a single arbitrary item from a command line
#[doc = example_cd!("any")]
#[doc = derive_ref!("any")]
pub fn any<K, T: 'static>(meta: &'static str, check: impl AnyCheck<K, T>) -> Anything<T> {
    let join = Rc::new(Cell::new(None));
    Anything {
        meta: Metavar(meta),
        help: None,
        join: join.clone(),
        check: check.into_boxed(join),
    }
}

impl<T: 'static> Parser for Anything<T> {
    type Output = T;

    async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<Self::Output, Error> {
        let r = ctx
            .await_passing_check(self.meta, self.help, self.check.clone())
            .await?;

        if r {
            self.join
                .take()
                .ok_or(Error::Silent("No value from passing check?"))
        } else {
            let item = crate::error::MissingItem::Pos { meta: self.meta };
            Err(Error::missing(item))
        }
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        visitor.item(Item::Positional(PositionalItem {
            meta: self.meta,
            help: self.help,
            strict: false,
        }))
    }
}

impl<T> Leaf for Anything<T> {}

/// Parse a single arbitrary item as a value using [`FromStr`]
#[doc = example_cd!("any_from_str")]
#[doc = derive_ref!("any_from_str")]
pub fn any_from_str<T: FromStr + 'static>(meta: &'static str) -> Anything<T>
where
    <T as FromStr>::Err: std::error::Error,
{
    any(meta, |os: &OsStr| parse_os_str(os).ok())
}
