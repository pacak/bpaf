//! [`Parser`] trait and related private helper traits

#![cfg_attr(doc, warn(unused_imports))]

use crate::{
    Ctx, Error, Exit,
    adapters::{
        CustomUsage, Fallback, FallbackStr, FallbackWith, Global, Group, Guard, Hide, Map,
        OptionParser, Optional, OrExit, Parse, ThenExit, WithOffset,
    },
    completions::CompHelp,
    composite::AndAlso,
    error::ParseFailure,
    help::custom::{HelpCallback, HelpItems, HelpLiteral},
    info::Info,
    macros::{derive_ref, example_c, example_cd},
    repeat::{Collect, Count, Last, Many, Many1},
    vault::Vault,
    visitors::Item,
};
use std::{borrow::Cow, boxed::Box, ffi::OsStr, marker::PhantomData, pin::Pin, rc::Rc};

#[derive(Debug, Copy, Clone, Ord, Eq, PartialEq, PartialOrd, Hash)]
/// Placeholder name used in help messages for [`crate::Argument`] and [`crate::Positional`]
pub struct Metavar(pub(crate) &'static str);
impl Metavar {
    #[inline(never)]
    pub fn width(&self) -> usize {
        let mut chars = 0;
        let mut angle = 0;
        for c in self.0.chars() {
            chars += 1;
            if !(c.is_ascii_digit() || c.is_ascii_uppercase() || c == '-' || c == '_') {
                angle = 2;
            }
        }
        chars + angle
    }
}

impl std::fmt::Display for Metavar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self
            .0
            .as_bytes()
            .iter()
            .all(|c| c.is_ascii_digit() || c.is_ascii_uppercase() || *c == b'-' || *c == b'_')
        {
            write!(f, "{}", self.0)
        } else {
            write!(f, "<{}>", self.0)
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq, PartialOrd, Ord, Hash)]
/// A newtype wrapper for [`Name`] to make it a [`crate::Literal`] name instead
///
/// So no `-` or `--` for [`Display`](std::fmt::Display) and a helper
pub struct Lit<'a>(pub(crate) Name<'a>);
impl Lit<'_> {
    pub(crate) fn into_owned(self) -> Lit<'static> {
        Lit(self.0.into_owned())
    }

    /// Check if value is a valid prefix for Name
    pub(crate) fn starts_with(&self, value: &str) -> bool {
        let mut b = [0; 4];
        match &self.0 {
            Name::Short(c) => c.encode_utf8(&mut b),
            Name::Long(cow) => cow.as_ref(),
        }
        .starts_with(value)
    }
}

impl PartialEq<OsStr> for Lit<'_> {
    fn eq(&self, other: &OsStr) -> bool {
        let mut buf = [0; 4];
        match &self.0 {
            Name::Short(s) => s.encode_utf8(&mut buf) == other,
            Name::Long(cow) => cow.as_ref() == other,
        }
    }
}

impl std::fmt::Display for Lit<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use std::fmt::Write as _;
        match &self.0 {
            Name::Short(s) => f.write_char(*s),
            Name::Long(l) => f.write_str(l),
        }
    }
}

/// Short or long name used by the parser
///
/// Long name has an implied double dash at the front and
/// can have multiple characters, short name has a single dash
/// and can contain just one character.
#[derive(Debug, Clone, Eq, PartialEq, PartialOrd, Ord, Hash)]
pub enum Name<'a> {
    Short(char),
    Long(Cow<'a, str>),
}

impl std::fmt::Display for Name<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Name::Short(s) => write!(f, "-{s}"),
            Name::Long(l) => write!(f, "--{l}"),
        }
    }
}

impl Name<'_> {
    pub(crate) fn into_owned(self) -> Name<'static> {
        match self {
            Name::Short(s) => Name::Short(s),
            Name::Long(cow) => Name::Long(Cow::Owned(cow.into_owned())),
        }
    }
}

/// Dyn compatible view of a parser tree used by [`Visitor`] traversal
///
/// [`Parser::visit`] and [`Visited::visit`] perform the same traversal.
///
/// All [`Parser`] implementations implement `Visited` through a blanket
/// implementation.
///
/// When both `Parser` and `Visited` are in scope, use qualified syntax to disambiguate:
///
/// ```diff
/// -self.visit(visitor)
/// +Parser::visit(&self, visitor)
/// ```
pub trait Visited {
    /// Walk the parser tree and report its entries to `visitor`
    ///
    /// Equivalent to [`Parser::visit`] for parser values. Call this method on
    /// the inner `&dyn Visited` passed to [`Visitor::option_parser`] or
    /// [`Visitor::item`] to continue traversal into nested parsers.
    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>);
}

impl<P: Parser> Visited for P {
    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        Parser::visit(self, visitor)
    }
}

/// Trait implemented by all parsers
///
/// `bpaf` composes parsers built from consumers such as
/// [`Named::argument`](crate::api::primitives::Named::argument) or
/// [`positional`](crate::Positional). All the parsers implement this
/// trait, this includes parsers transformed by methods of this trait.
///
/// Individual parser types are rarely named, most values can be kept as
/// `impl Parser<Output = T>`. Convert a composed parser into a top level
/// [`OptionParser`] with [`Parser::to_options`].
pub trait Parser {
    /// The type of value produced by the parser
    type Output: 'static;

    #[doc(hidden)]
    fn eval<'p>(&'p self, ctx: Ctx<'p>) -> impl Future<Output = Result<Self::Output, Error>> + 'p;

    /// Walk the parser tree and report its entries to `visitor`
    ///
    /// This is the entry point for a [`Visitor`] traversal. See the
    /// [`visit` module](crate::visit).
    ///
    /// [`Visited::visit`] provides the same operation in a dyn compatible way.
    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>);

    /// Replace how this parser renders in the `--help` output with a static string
    ///
    /// The parser still uses the inner parser for parsing and usage, while the
    /// `--help` output shows the supplied text in place of the generated help
    /// entry.
    ///
    #[doc = example_cd!("help_literal")]
    #[doc = derive_ref!("help_literal")]
    fn help_literal(self, text: &'static str) -> HelpLiteral<Self>
    where
        Self: Sized,
    {
        HelpLiteral { inner: self, text }
    }

    /// Replace the help output of this parser with text from a callback
    ///
    /// The callback receives [`HelpItems`] for the inner parser and returns the
    /// help text to display in their place. The callback changes the `--help`
    /// output only and doesn't affect parsing.
    ///
    #[doc = example_cd!("help_callback")]
    #[doc = derive_ref!("help_callback")]
    fn help_callback<F>(self, map: F) -> HelpCallback<Self, F>
    where
        Self: Sized,
        F: Fn(HelpItems) -> String,
    {
        HelpCallback {
            inner: self,
            cb: map,
        }
    }

    /// Convert the parser into a cloneable, reference counted version
    ///
    /// The resulting parser implements [`Clone`] and erases the concrete parser
    /// type, so it can be reused in multiple places or selected at runtime
    /// between parsers with different concrete types but the same output.
    ///
    #[doc = example_c!("rc")]
    fn into_rc(self) -> RcParser<Self::Output>
    where
        Self: Sized + 'static,
    {
        RcParser(Rc::new(self))
    }

    /// Convert the parser into a boxed version
    ///
    /// Boxing erases the concrete parser type, so branches that produce the
    /// same output but have different parser types can be selected at runtime.
    ///
    #[doc = example_cd!("boxed")]
    #[doc = derive_ref!("boxed")]
    fn into_box(self) -> BoxParser<Self::Output>
    where
        Self: Sized + 'static,
    {
        BoxParser(Box::new(self))
    }

    /// Apply a pure transformation to the value produced by this parser
    ///
    /// The transformation can't fail and doesn't change the `--help` output.
    /// Use [`Parser::parse`] for a fallible transformation.
    ///
    #[doc = example_cd!("map")]
    #[doc = derive_ref!("map")]
    fn map<F, R>(self, map: F) -> Map<Self, F, R>
    where
        Self: Sized,
        F: Fn(Self::Output) -> R + 'static,
        R: 'static,
    {
        Map {
            inner: self,
            ctx: PhantomData,
            map,
        }
    }
    /// Apply a fallible transformation to the value produced by this parser
    ///
    /// If the transformation returns an error, `bpaf` reports it as a parsing
    /// error. Use [`Parser::map`] for an infallible transformation and
    /// [`Parser::guard`] for validation with a fixed message.
    ///
    #[doc = example_cd!("parse")]
    #[doc = derive_ref!("parse")]
    fn parse<F, R, E>(self, f: F) -> Parse<Self, F, E, R>
    where
        Self: Sized,
        F: Fn(Self::Output) -> Result<R, E>,
        E: ToString,
    {
        Parse {
            inner: self,
            ctx: PhantomData,
            f,
        }
    }

    /// Share state between parsers in the currently executed parser
    ///
    /// The closure receives a mutable [`Storage`](crate::vault::Storage) and
    /// the value produced by the inner parser, then returns a [`Result`] with
    /// the value this parser produces. Returning `Err` reports a parsing error.
    /// See the [`vault`](crate::vault) module for details.
    ///
    #[doc = example_cd!("vault")]
    #[doc = derive_ref!("vault")]
    fn vault<F, E, R>(self, f: F) -> Vault<Self, F>
    where
        Self: Sized,
        F: for<'v> Fn(&'v mut crate::vault::Storage, Self::Output) -> Result<R, E>,
        E: ToString,
        R: 'static,
    {
        Vault { inner: self, op: f }
    }

    /// Make the value produced by this parser optional
    ///
    /// The parser produces `Some` when the inner parser finds its item and
    /// `None` when the item is absent. Errors caused by invalid input still
    /// pass through.
    ///
    #[doc = example_cd!("optional")]
    #[doc = derive_ref!("optional")]
    fn optional(self) -> Optional<Self>
    where
        Self: Sized + 'static,
    {
        Optional {
            inner: self,
            catch: false,
        }
    }

    /// Only accept this parser's item at the start of the command line
    ///
    /// The parser runs before the other parsers and doesn't skip over leading
    /// items to find its own. Multiple anchored parsers run sequentially in the
    /// order they appear, and each runs only once. Combine it with `optional`,
    /// `switch` or `fallback` to make the anchored item optional.
    ///
    #[doc = example_cd!("anchor_start")]
    #[doc = derive_ref!("anchor_start")]
    fn anchor_start(self) -> crate::adapters::AnchorStart<Self>
    where
        Self: Sized,
    {
        crate::adapters::AnchorStart { inner: self }
    }

    /// Parse the inner parser zero or more times
    ///
    /// The parser collects the values into a [`Vec`] and succeeds with an empty
    /// vector when the inner parser doesn't find its item. Use
    /// [`Parser::some`] to require at least one value.
    ///
    #[doc = example_cd!("many")]
    #[doc = derive_ref!("many")]
    fn many(self) -> Many<Self::Output>
    where
        Self: Sized + 'static,
    {
        Many {
            inner: self.into_box(),
        }
    }

    /// Collect values produced by the inner parser into a `FromIterator` type
    ///
    /// The parser runs the inner parser repeatedly and collects all the values
    /// into `C`. Use [`Parser::many`] to collect values into a [`Vec`].
    ///
    #[doc = example_cd!("collect")]
    #[doc = derive_ref!("collect")]
    fn collect<C>(self) -> Collect<C, Self::Output>
    where
        Self: Sized + 'static,
    {
        Collect {
            inner: self.into_box(),
            ctx: PhantomData,
            min: 0,
            max: u32::MAX,
        }
    }

    /// Parse the inner parser one or more times
    ///
    /// The parser collects the values into a [`Vec`]. When the inner parser
    /// doesn't find any items, `bpaf` reports the supplied message as a missing
    /// item. Use [`Parser::many`] for zero or more values.
    ///
    #[doc = example_cd!("some")]
    #[doc = derive_ref!("some")]
    fn some(self, message: &'static str) -> Many1<Self::Output>
    where
        Self: Sized + 'static,
    {
        Many1 {
            inner: self.into_box(),
            message,
        }
    }

    /// Count how many times the inner parser succeeds
    ///
    /// The parser produces a `usize` and succeeds with zero when the inner
    /// parser doesn't find any items.
    ///
    #[doc = example_cd!("count")]
    #[doc = derive_ref!("count")]
    fn count(self) -> Count<Self::Output>
    where
        Self: Sized + 'static,
    {
        Count {
            inner: self.into_box(),
        }
    }

    /// Keep only the last value produced by the inner parser
    ///
    /// The parser runs the inner parser repeatedly and produces the last value
    /// it finds. When the inner parser doesn't find any items, `bpaf` reports a
    /// missing item.
    ///
    #[doc = example_cd!("last")]
    #[doc = derive_ref!("last")]
    fn last(self) -> Last<Self::Output>
    where
        Self: Sized + 'static,
    {
        Last {
            inner: self.into_box(),
        }
    }

    /// Convert a composed parser into a top level [`OptionParser`]
    ///
    /// `OptionParser` handles `--help`, prints errors and exit codes, and
    /// exposes methods to customize the help output.
    ///
    #[doc = example_cd!("to_options")]
    fn to_options(self) -> OptionParser<Self::Output>
    where
        Self: Sized + 'static,
    {
        OptionParser {
            inner: self.into_box(),
            info: Default::default(),
        }
    }

    /// Validate the value produced by this parser with a predicate
    ///
    /// When the predicate returns `false`, `bpaf` reports the supplied message
    /// as a parsing error. Use [`Parser::parse`] when the error message depends
    /// on the value.
    ///
    #[doc = example_cd!("guard")]
    #[doc = derive_ref!("guard")]
    fn guard<F>(self, check: F, message: &'static str) -> Guard<Self, F>
    where
        Self: Sized,
        F: Fn(&Self::Output) -> bool,
    {
        Guard {
            inner: self,
            check,
            message,
        }
    }

    /// Hide this parser and its items from the `--help` output and the usage line
    ///
    /// The parser still parses its items. Use [`Parser::hide_usage`] to hide
    /// the item from the usage line only.
    ///
    #[doc = example_cd!("hide")]
    #[doc = derive_ref!("hide")]
    fn hide(self) -> Hide<Self>
    where
        Self: Sized,
    {
        Hide {
            inner: self,
            only_usage: false,
        }
    }

    /// Hide this parser and its items from the usage line
    ///
    /// `bpaf` still lists the item under "Available options".
    ///
    #[doc = example_cd!("hide")]
    #[doc = derive_ref!("hide_usage")]
    fn hide_usage(self) -> Hide<Self>
    where
        Self: Sized,
    {
        Hide {
            inner: self,
            only_usage: true,
        }
    }

    /// Replace how this parser renders in the usage line
    ///
    /// The parser still accepts the same items, only the usage line changes. An
    /// empty string removes the parser from the usage line.
    ///
    #[doc = example_cd!("custom_usage")]
    #[doc = derive_ref!("custom_usage")]
    fn custom_usage(self, usage: &'static str) -> CustomUsage<Self>
    where
        Self: Sized,
    {
        CustomUsage { inner: self, usage }
    }

    /// Provide a value when this parser fails to find its item
    ///
    /// The fallback covers a missing item, but not errors caused by invalid
    /// input. Attach `display_fallback`, `debug_fallback` or `format_fallback`
    /// to show the fallback value in the `--help` output.
    ///
    #[doc = example_cd!("fallback")]
    #[doc = derive_ref!("fallback")]
    fn fallback(self, value: Self::Output) -> Fallback<Self::Output, Self>
    where
        Self: Sized,
    {
        Fallback {
            inner: self,
            value,
            pprint: None,
        }
    }

    /// Provide a fallback value as a string parsed with [`FromStr`](std::str::FromStr)
    ///
    /// The parser parses the fallback with the target type's
    /// [`FromStr`](std::str::FromStr) instance when the inner parser fails to
    /// find its item. The fallback doesn't cover errors caused by invalid input.
    /// Attach `display_fallback`, `debug_fallback` or `format_fallback` to show
    /// the fallback value in the `--help` output.
    ///
    #[doc = example_cd!("fallback_str")]
    #[doc = derive_ref!("fallback_str")]
    fn fallback_str(self, value: &'static str) -> FallbackStr<Self>
    where
        Self: Sized,
    {
        FallbackStr {
            inner: self,
            fallback: value,
            pprint: None,
        }
    }

    /// Call a closure to produce a value when this parser fails to find its item
    ///
    /// The closure returns a `Result`. `bpaf` reports an error from the closure
    /// as a parsing error. The fallback covers a missing item, but not errors
    /// caused by invalid input.
    ///
    #[doc = example_cd!("fallback_with")]
    #[doc = derive_ref!("fallback_with")]
    fn fallback_with<F, E>(self, fallback: F) -> FallbackWith<Self, F, E>
    where
        Self: Sized,
        F: Fn() -> Result<Self::Output, E>,
        E: ToString,
    {
        FallbackWith {
            inner: self,
            fallback,
            ctx: PhantomData,
        }
    }

    /// Render the inner parser in a titled section of the help output
    ///
    /// The items of the inner parser move under the supplied title instead of
    /// the default section.
    ///
    #[doc = example_cd!("group_help")]
    #[doc = derive_ref!("group_help")]
    fn group_help(self, help: &'static str) -> Group<Self>
    where
        Self: Sized,
    {
        Group {
            inner: self,
            title: help,
            descr: None,
        }
    }

    /// Return the position of the item in the argument list together with the parsed value
    ///
    /// The first element of the tuple is `Some(offset)` when the inner parser
    /// finds its item and `None` when the item is not found, for example when a
    /// fallback value is used. Only primitive parsers can use `offset`.
    ///
    #[doc = example_cd!("offset")]
    #[doc = derive_ref!("offset")]
    fn offset(self) -> WithOffset<Self>
    where
        Self: Sized + Leaf,
    {
        WithOffset { inner: self }
    }

    /// Exit when the inner parser succeeds
    ///
    /// The closure receives the value produced by the inner parser and returns
    /// an [`Exit`]. Use [`Exit::success`] to print a message to stdout and exit
    /// with code 0, [`Exit::failure`] to print an error to stderr and exit
    /// with code 1, or [`Exit::current_parser`] to stop the nearest enclosing
    /// parser scope early and produce a value from the triggered parser without
    /// exiting. Pending sibling parsers are terminated and enclosing
    /// combinators still follow their usual success rules.
    ///
    /// Parsing failures pass through unchanged. See also [`Parser::or_exit`]
    ///
    #[doc = example_cd!("then_exit")]
    #[doc = derive_ref!("then_exit")]
    fn then_exit<T>(self, exit: impl Fn(Self::Output) -> Exit<T> + 'static) -> ThenExit<T, Self>
    where
        Self: Sized,
    {
        ThenExit {
            inner: self,
            exit: Box::new(exit),
        }
    }

    /// Replace a parsing failure with a custom exit
    ///
    /// When the inner parser fails, the closure receives [`ParseFailure`] and
    /// returns an [`Exit`].
    ///
    /// Use [`Exit::success`] to print a message to stdout and exit
    /// with code 0, [`Exit::failure`] to print an error to stderr and exit
    /// with code 1, or [`Exit::current_parser`] to stop the nearest enclosing
    /// parser scope early and produce a value from the triggered parser without
    /// exiting. Pending sibling parsers are terminated and enclosing
    /// combinators still follow their usual success rules. Parsing failures
    /// pass through unchanged.
    ///
    /// Successful parsing is not affected. See also [`Parser::then_exit`]
    ///
    #[doc = example_cd!("or_exit")]
    #[doc = derive_ref!("or_exit")]
    fn or_exit(self, exit: impl Fn(ParseFailure) -> Exit<Self::Output> + 'static) -> OrExit<Self>
    where
        Self: Sized,
    {
        OrExit {
            inner: self,
            exit: Box::new(exit),
        }
    }

    /// Combine this parser with an alternative that produces the same type
    ///
    /// `bpaf` tries both parsers. When both succeed, the parser that consumes
    /// more input wins; if they consume the same amount, the leftmost parser
    /// wins. Use `construct!([a, b, c])` to combine more alternatives.
    ///
    #[doc = example_cd!("or_else")]
    #[doc = derive_ref!("or_else")]
    fn or_else(
        self,
        other: impl Parser<Output = Self::Output> + 'static,
    ) -> crate::api::composite::Sum<Self::Output>
    where
        Self: Sized + 'static,
    {
        crate::api::composite::Sum {
            items: vec![self.into_box(), other.into_box()],
        }
    }

    /// Run another parser alongside this parser, discarding its result
    ///
    /// Both parsers see the same command line and must succeed. The result of
    /// this (`self`) parser is kept, the `other` parser must produce `()`.
    ///
    #[doc = example_cd!("and_also")]
    #[doc = derive_ref!("and_also")]
    fn and_also(self, other: impl Parser<Output = ()> + 'static) -> AndAlso<Self>
    where
        Self: Sized + 'static,
    {
        AndAlso {
            inner: self,
            also: vec![other.into_box()],
        }
    }

    /// Set a shorter help description for shell completions
    ///
    /// The `--help` output keeps the original help message, while shell
    /// completions display this description instead.
    ///
    /// The override applies to option name candidates and to the metavar
    /// candidate shown before a value is entered. It does not apply to value
    /// completions.
    ///
    #[doc = example_cd!("comp_help")]
    #[doc = derive_ref!("comp_help")]
    fn comp_help(self, help: &'static str) -> CompHelp<Self>
    where
        Self: Sized,
    {
        CompHelp { inner: self, help }
    }

    /// Make this parser's items available in every subcommand
    ///
    /// Global parsers accept their items before or after a subcommand and
    /// appear under a separate "Global options" section in the `--help` output,
    /// including the help page of each subcommand.
    ///
    #[doc = example_cd!("global")]
    #[doc = derive_ref!("global")]
    fn global(self) -> Global<Self>
    where
        Self: Sized,
    {
        Global { inner: self }
    }
}

/// Kind of traversal performed by a [`Visitor`]
///
/// Parsers inspect this value through [`Visitor::identify`] to decide which
/// items and representations to emit for the current pass.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum VKind {
    /// Collect parser information for error messages and suggestions
    Error,
    /// Render the compact usage line
    Usage,
    /// Render the full help output
    Help,
}

/// Receives a traversal of a parser tree
///
/// `bpaf` uses this traversal to render help and usage lines, build
/// documentation, and diagnose parsing errors. [`Parser::visit`] drives a
/// visitor through the parser tree: traversal starts at
/// [`Visitor::option_parser`], terminal entries are reported through
/// [`Visitor::item`], and composite parsers bracket their children with
/// [`Visitor::push_group`] and [`Visitor::pop_group`].
///
/// Parsers inspect [`Visitor::identify`] to decide what to emit for the
/// current pass. Implementations usually collect or render the reported items
/// and choose whether to descend into nested parsers through [`Visited::visit`].
///
/// This is a low-level protocol for customizing rendering. Use
/// [`Parser::help_callback`] or [`Parser::help_literal`] to change help output
/// without implementing a visitor.
pub trait Visitor<'a> {
    /// Top level of the parser, should be visited just once, at the beginning of the evaluation
    ///
    /// `info` contains parser metadata - header, description, footer and a custom usage.
    /// `inner` is a way to visit the inner parser as a whole, possibly with a different visitor.
    ///
    /// To continue traversal into the parser tree, call [`Visited::visit`] on `inner`.
    /// Skipping that call visits nothing below the top level.
    fn option_parser(&mut self, info: &'a Info, inner: &'a dyn Visited);

    /// Reports a single item produced during traversal
    ///
    /// Items describe named flags and arguments, positional items, subcommands,
    /// literals, or pre-rendered help text. The visitor decides whether to
    /// collect, render, or ignore each item.
    ///
    /// Some items contain nested parsers. Call [`Visited::visit`] on their inner
    /// parser when traversal should continue into that subtree.
    fn item(&mut self, item: Item<'a>);

    /// Returns which kind of output the current traversal produces
    ///
    /// Parsers use this to decide whether to emit an item or choose a
    /// pass-specific representation. See [`VKind`] for the available passes.
    fn identify(&self) -> VKind;

    /// Opens a group of items produced by a composite parser
    ///
    /// Parsers call this method before visiting the children of the group and
    /// call [`Visitor::pop_group`] after all of them have been visited. Calls
    /// are properly nested, so visitors that depend on grouping can store
    /// `group` on a stack. Visitors that don't depend on grouping may ignore
    /// this call.
    fn push_group(&mut self, group: VisitGroup);

    /// Closes the most recent group opened by [`Visitor::push_group`]
    ///
    /// Called after all items and nested groups inside the parser combinator
    /// have been visited. Each call matches the most recent unmatched
    /// [`Visitor::push_group`] call.
    fn pop_group(&mut self);
}

/// Kind of group reported while traversing a parser tree
///
/// Parsers call [`Visitor::push_group`] before visiting a group of items and
/// [`Visitor::pop_group`] after visiting it. The variant describes how the
/// items in the group relate to each other.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum VisitGroup {
    /// inner parser can succeed multiple times, required unless made optional
    Many,
    /// inner parser can succeed with no input
    Optional,
    /// product group, all members must succeed
    Prod,
    /// sum group, exactly one member must succeed
    Sum,
    /// items visible across all subcommands
    Global,
}

/// Helper trait that allows shoving non-dyn compatible trait [`Parser`] into an [`Rc`]
trait DynParser<T: 'static> {
    fn dyn_eval<'p>(&'p self, ctx: Ctx<'p>)
    -> Pin<Box<dyn Future<Output = Result<T, Error>> + 'p>>;
    fn dyn_visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>);
}

impl<T: 'static, P: Parser<Output = T>> DynParser<T> for P {
    fn dyn_eval<'p>(
        &'p self,
        ctx: Ctx<'p>,
    ) -> Pin<Box<dyn Future<Output = Result<T, Error>> + 'p>> {
        Box::pin(<Self as Parser>::eval(self, ctx))
    }
    fn dyn_visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        self.visit(visitor);
    }
}

impl<T: 'static> Parser for RcParser<T> {
    type Output = T;

    fn eval<'p>(&'p self, ctx: Ctx<'p>) -> impl Future<Output = Result<T, Error>> {
        self.0.as_ref().dyn_eval(ctx)
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        self.0.as_ref().dyn_visit(visitor)
    }

    fn into_rc(self) -> Self {
        self
    }
}

/// Reference counted boxed [`Parser<Output = T>`](Parser)
///
/// Created with [`Parser::into_rc`]
#[repr(transparent)]
pub struct RcParser<T>(Rc<dyn DynParser<T>>);

impl<T> Clone for RcParser<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

/// Heap allocated boxed [`Parser<Output = T>`](Parser)
///
/// Created with [`Parser::into_box`]
#[repr(transparent)]
pub struct BoxParser<T>(Box<dyn DynParser<T>>);

impl<T: 'static> Parser for BoxParser<T> {
    type Output = T;

    fn eval<'p>(&'p self, ctx: Ctx<'p>) -> impl Future<Output = Result<T, Error>> {
        self.0.as_ref().dyn_eval(ctx)
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        self.0.as_ref().dyn_visit(visitor)
    }

    fn into_box(self) -> Self {
        self
    }
}

#[diagnostic::on_unimplemented(
    message = "Leaf is a marker trait that is only implemented for atomic parsers, not constructed ones"
)]
/// The idea is to have a marker trait for parsers that can either fail or succeed, but not in
/// between. For example, `construct!(a, b)` will remain in partially succeeded state once either
/// matches and will remain in this state until b either succeeds or fails.
///
/// Main problem with partially succeeding parsers is that catching errors from them can lead to
/// data loss, but also the concept of "this parser started here" becomes blurry.
pub trait Leaf {}

macro_rules! tuple_impl {
    ($( $name:ident)+) => {
        impl<$( $name: Parser + 'static),+> Parser for ($($name),+) {
            type Output = ($( $name::Output ),+);

            async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<Self::Output, Error> {
                #![allow(non_snake_case)]
                let ($( $name ),+) = &self;
                $( let $name = ctx.spawn(crate::Kind::Prod, $name);)+
                ctx.wait_for_children().await;
                let mut err = None;
                $( let $name = $name.take().map_err(|e| e.append_to(&mut err));)+

                if let Some(err) = err {
                    Err(err)
                } else {
                    Ok(($($name?),+))
                }
            }

            fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
                #![allow(non_snake_case)]
                visitor.push_group(VisitGroup::Prod);
                let ($( $name ),+) = &self;
                $($name.visit(visitor); )+
                visitor.pop_group();
            }
        }
    };
}

tuple_impl! { A B }
tuple_impl! { A B C }
tuple_impl! { A B C D }
tuple_impl! { A B C D E }
tuple_impl! { A B C D E F }
tuple_impl! { A B C D E F G }
tuple_impl! { A B C D E F G H }
tuple_impl! { A B C D E F G H I }
tuple_impl! { A B C D E F G H I J }
tuple_impl! { A B C D E F G H I J K }
tuple_impl! { A B C D E F G H I J K L }
