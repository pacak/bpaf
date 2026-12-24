pub(crate) mod errors;
pub(crate) mod help;
pub(crate) mod usage;

use crate::{
    Name, Named, Visitor,
    arg::Adjacency,
    traits::{VisitGroup, Visited},
    utils::damerau_levenshtein,
};
use std::{borrow::Cow, ffi::OsStr};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub(crate) enum ShortLong<'a> {
    Short(char),
    Long(&'a str),
    Both(char, &'a str),
}

impl<'a> ShortLong<'a> {
    fn new(short: Option<char>, long: Option<&'a str>) -> Option<Self> {
        match (short, long) {
            (None, None) => None,
            (Some(s), None) => Some(ShortLong::Short(s)),
            (None, Some(l)) => Some(ShortLong::Long(l)),
            (Some(s), Some(l)) => Some(ShortLong::Both(s, l)),
        }
    }

    pub(crate) fn from_names(names: &'a [Name<'_>]) -> Option<Self> {
        let mut short = None;
        let mut long = None;
        for name in names {
            match name {
                Name::Short(s) => short = short.or(Some(*s)),
                Name::Long(l) => long = long.or(Some(l.as_ref())),
            }
        }
        Self::new(short, long)
    }

    pub(crate) fn from_lits(names: &'a [crate::Lit<'_>]) -> Option<Self> {
        let mut short = None;
        let mut long = None;
        for name in names {
            match &name.0 {
                Name::Short(s) => short = short.or(Some(*s)),
                Name::Long(l) => long = long.or(Some(l.as_ref())),
            }
        }
        Self::new(short, long)
    }

    pub(crate) fn col_width(&self) -> usize {
        4 + match self {
            // `-f`
            ShortLong::Short(_) => 2,
            // `-f, --foo` or `    --foo`
            ShortLong::Both(_, l) | ShortLong::Long(l) => 6 + crate::console_writer::char_width(l),
        }
    }
}

/// Single help entry or traversal event
#[derive(Debug)]
pub enum Item<'a> {
    /// Named flag or switch
    Flag(FlagItem<'a>),

    /// Named option that takes a value
    Arg(ArgItem<'a>),

    /// Positional item
    Positional(PositionalItem<'a>),

    /// Subcommand
    Command(CommandItem<'a>),

    /// Literal argument
    Literal(LiteralItem<'a>),

    /// Parser nested inside another parser
    ///
    /// Items in the inner parser belong to a single adjacent group and must succeed all
    /// at once.
    ///
    /// For `--help` all the inner parsers go under the trigger (name) parser in a separate block:
    ///
    /// ```text
    ///     --name <A> <B> <C> ... help for name part
    ///       <A> ... help for A
    ///       <B> ... help for B
    ///       <C> ... help for C
    ///     <- blank line
    /// ```
    Nested(NestedItem<'a>),

    /// Custom help section
    Section(SectionItem<'a>),

    /// Pre-rendered help text
    ///
    /// Produced by [`Parser::help_literal`](crate::Parser::help_literal) or
    /// [`Parser::help_callback`](crate::Parser::help_callback).
    Rendered { text: Cow<'a, str> },
}

/// Help entry for a named flag or switch
///
/// `Display` impl renders it in a usual way
#[derive(Debug, Clone, Copy)]
pub struct FlagItem<'a> {
    pub(crate) named: &'a crate::Named,
}

/// Help entry for a named option that takes a value
///
/// `Display` impl renders it in a usual way
#[derive(Debug, Clone, Copy)]
pub struct ArgItem<'a> {
    pub(crate) named: &'a crate::Named,
    pub(crate) meta: crate::Metavar,
}

/// Help entry for a positional item
///
/// `Display` impl renders it in a usual way
#[derive(Debug, Clone, Copy)]
pub struct PositionalItem<'a> {
    pub(crate) meta: crate::Metavar,
    pub(crate) help: Option<&'a str>,
    pub(crate) strict: bool,
}

/// Help entry for a subcommand
///
/// Represents a command parser with its names, help message, and nested help
/// entries for the parser attached to the subcommand.
///
/// `Display` impl renders it in a usual way
#[derive(Clone, Copy)]
pub struct CommandItem<'a> {
    pub(crate) names: &'a [crate::Lit<'static>],
    pub(crate) help: Option<&'a str>,
    pub(crate) inner: &'a dyn Visited,
}

/// Help entry for a literal argument
///
/// `Display` impl renders it in a usual way
#[derive(Clone, Copy, Debug)]
pub struct LiteralItem<'a> {
    pub(crate) names: &'a [crate::Lit<'static>],
    pub(crate) help: Option<&'a str>,
    pub(crate) env: &'a [&'static str],
}

/// Help entry for a nested parser
#[derive(Clone, Copy)]
pub struct NestedItem<'a> {
    pub(crate) outer: &'a dyn Visited,
    pub(crate) inner: &'a dyn Visited,
}

/// Help entry for a custom help section
///
/// Represents a group of help entries with a title and optional description,
/// created with the `group_help` API.
#[derive(Clone, Copy)]
pub struct SectionItem<'a> {
    pub(crate) title: &'a str,
    pub(crate) descr: Option<&'a str>,
    pub(crate) inner: &'a dyn Visited,
}

/// Display helper that emits a custom section header
///
/// Writes a section title in the same format used for [`SectionItem`] so custom
/// help callbacks can introduce their own sections.
pub struct Section<'a>(
    /// Section title text
    pub &'a str,
);
