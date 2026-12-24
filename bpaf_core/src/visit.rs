//! Types for traversing the parser tree with a custom [`Visitor`]
//!
//! Nested parsers are exposed as `&dyn Visited`. Call [`Visited::visit`] on
//! them to continue traversal into that subtree.
//!
//! This is a low-level API for fetching information about parsers.
//!
//! # Example
//!
//! ```
//! use bpaf::visit::{Info, Item, VKind, VisitGroup, Visited, Visitor};
//! use bpaf::{Parser, short};
//!
//! struct Counter {
//!     items: usize,
//! }
//!
//! impl<'a> Visitor<'a> for Counter {
//!     fn option_parser(&mut self, _: &'a Info, inner: &'a dyn Visited) {
//!         inner.visit(self);
//!     }
//!
//!     fn item(&mut self, _: Item<'a>) {
//!         self.items += 1;
//!     }
//!
//!     fn identify(&self) -> VKind {
//!         VKind::Help
//!     }
//!
//!     fn push_group(&mut self, _: VisitGroup) {}
//!
//!     fn pop_group(&mut self) {}
//! }
//!
//! let parser = short('a').long("alpha").switch().to_options();
//! let mut counter = Counter { items: 0 };
//! parser.visit(&mut counter);
//! assert_eq!(counter.items, 1);
//! ```

pub use crate::{
    info::Info,
    traits::{Name, VKind, VisitGroup, Visited, Visitor},
    visitors::{
        ArgItem, CommandItem, FlagItem, Item, LiteralItem, NestedItem, PositionalItem, Section,
        SectionItem,
    },
};
