use std::borrow::Cow;

use crate::{
    Ctx, Error, Name, Parser, VKind, Visited, Visitor,
    console_writer::{
        HEADER as STYLE_HEADER, LITERAL as STYLE_LITERAL, METAVAR as STYLE_METAVAR,
        TEXT as STYLE_TEXT,
    },
    info::Info,
    traits::{Leaf, VisitGroup},
    visitors::help::Place,
};

pub use crate::visitors::{
    ArgItem, CommandItem, FlagItem, Item, LiteralItem, NestedItem, PositionalItem, Section,
    SectionItem,
};

#[cfg_attr(test, derive(Eq, PartialEq))]
#[derive(Debug, Copy, Clone)]
pub(crate) enum Block {
    Start(Place),
    EndSection,
    /// Open a section without adjusting the place. Needed for the nested parser
    Same,
}

pub(crate) const T: &str = STYLE_TEXT;
pub(crate) const H: &str = STYLE_HEADER;

macro_rules! block_codes {
    ($(
        $(#[$meta:meta])*
        $vis:vis const $name:ident = $code:literal => $block:expr;
    )*) => {
        $(
            $(#[$meta])*
            $vis const $name: &str = concat!("\u{1B}[", $code, "m");
        )*

        impl TryFrom<u32> for Block {
            type Error = ();

            fn try_from(value: u32) -> Result<Self, Self::Error> {
                match value {
                    $($code => Ok($block),)*
                    _ => Err(()),
                }
            }
        }
    };
}

block_codes! {
    /// Switch rendering to the named options section
    ///
    /// Custom help text after this marker is placed with options and arguments.
    pub const NAMED = 12 => Block::Start(Place::Named);
    /// Switch rendering to the positional items section
    ///
    /// Custom help text after this marker is placed with positional parsers.
    pub const POS = 13 => Block::Start(Place::Pos);
    /// Switch rendering to the commands and literals section
    ///
    /// Custom help text after this marker is placed with commands and literals.
    pub const CMD = 14 => Block::Start(Place::Command);
    /// Start a custom help section
    ///
    /// The following text is rendered as its own section; close it with [`END`].
    pub const CUSTOM = 15 => Block::Start(Place::Section);
    /// Close a custom section or nested block
    ///
    /// Counterpart to [`CUSTOM`] and to nested parser help output.
    pub const END = 16 => Block::EndSection;
    /// Switch rendering to the program description
    ///
    /// Custom help text after this marker is rendered as the description.
    pub const DESCR = 17 => Block::Start(Place::Descr);
    /// Switch rendering to the usage line
    ///
    /// Custom help text after this marker is rendered in place of generated usage.
    pub const USAGE = 18 => Block::Start(Place::Usage);
    /// Switch rendering to the help header
    ///
    /// Custom help text after this marker is rendered in the header section.
    pub const HEADER = 19 => Block::Start(Place::Header);
    /// Switch rendering to the help footer
    ///
    /// Custom help text after this marker is rendered in the footer section.
    pub const FOOTER = 20 => Block::Start(Place::Footer);
    pub(crate) const SAME = 21 => Block::Same;
}

/// Parser that renders a help entry from a static string
///
/// Created with [`Parser::help_literal`].
pub struct HelpLiteral<P> {
    pub(crate) inner: P,
    pub(crate) text: &'static str,
}

impl<P: Parser> Parser for HelpLiteral<P> {
    type Output = P::Output;

    fn eval<'p>(
        &'p self,
        ctx: Ctx<'p>,
    ) -> impl std::future::Future<Output = Result<P::Output, Error>> {
        self.inner.eval(ctx)
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        if visitor.identify() == VKind::Help {
            visitor.item(Item::Rendered {
                text: Cow::Borrowed(self.text),
            });
        } else {
            self.inner.visit(visitor)
        }
    }
}

impl<P: Leaf> Leaf for HelpLiteral<P> {}

/// Parser that renders custom help text with a callback
///
/// Created with [`Parser::help_callback`].
pub struct HelpCallback<P, F> {
    pub(crate) inner: P,
    pub(crate) cb: F,
}

impl<P: Parser, F: Fn(HelpItems) -> String> Parser for HelpCallback<P, F> {
    type Output = P::Output;

    fn eval<'p>(
        &'p self,
        ctx: Ctx<'p>,
    ) -> impl std::future::Future<Output = Result<P::Output, Error>> {
        self.inner.eval(ctx)
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        if visitor.identify() == VKind::Help {
            let items = collect_help_items(&self.inner);
            visitor.item(Item::Rendered {
                text: Cow::Owned((self.cb)(items)),
            });
        } else {
            self.inner.visit(visitor)
        }
    }
}

/// Collection of help entries to be rendered from a parser
///
/// Each entry describes one flag, argument, positional item, command, literal,
/// nested parser, section, or pre-rendered text. `HelpItems` is passed to the
/// callback in [`Parser::help_callback`];
///
/// Effectively a `Vec<Item>` but with a few helpers and instances changed:
/// - `Display` instance renders all the items inside unchanged,
///   `.help_callback(|h| format!("{h}"))` is a no-op
/// - [`HelpItems::flag`], etc helpers. return an inner item if it's the only one.
///   Designed to help to change the appearance of a single item while giving
///   access to names and help message.
///
/// [`Display`](std::fmt::Display) formatting with one entry per line.
pub struct HelpItems<'a>(Vec<Item<'a>>);

impl<'a> std::fmt::Debug for HelpItems<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.as_slice().fmt(f)
    }
}

impl std::fmt::Display for HelpItems<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for item in &self.0 {
            writeln!(f, "{item}")?;
        }
        Ok(())
    }
}

macro_rules! help_items_accessors {
    ($(
        $(#[$meta:meta])*
        fn $name:ident() -> Option<&$item:ty> = $variant:ident;
    )*) => {
        $(
            $(#[$meta])*
            pub fn $name(&self) -> Option<&$item> {
                match self.0.as_slice() {
                    [Item::$variant(item)] => Some(item),
                    _ => None,
                }
            }
        )*
    };
}

impl<'a> HelpItems<'a> {
    help_items_accessors! {
        /// Return the flag item iff it is the only entry
        fn flag() -> Option<&FlagItem<'a>> = Flag;

        /// Return the argument item iff it is the only entry
        fn arg() -> Option<&ArgItem<'a>> = Arg;

        /// Return the positional item iff it is the only entry
        fn positional() -> Option<&PositionalItem<'a>> = Positional;

        /// Return the command item iff it is the only entry
        fn command() -> Option<&CommandItem<'a>> = Command;

        /// Return the literal item iff it is the only entry
        fn literal() -> Option<&LiteralItem<'a>> = Literal;

        /// Return the nested item iff it is the only entry
        fn nested() -> Option<&NestedItem<'a>> = Nested;

        /// Return the section item iff it is the only entry
        fn section() -> Option<&SectionItem<'a>> = Section;
    }

    /// Return pre-rendered help text iff it is the only entry
    pub fn rendered(&self) -> Option<&str> {
        match self.0.as_slice() {
            [Item::Rendered { text }] => Some(text.as_ref()),
            _ => None,
        }
    }
}

impl<'a> IntoIterator for HelpItems<'a> {
    type Item = Item<'a>;

    type IntoIter = <Vec<Item<'a>> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a, 's> IntoIterator for &'s HelpItems<'a> {
    type Item = &'s Item<'a>;

    type IntoIter = std::slice::Iter<'s, Item<'a>>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<'a> AsRef<[Item<'a>]> for HelpItems<'a> {
    fn as_ref(&self) -> &[Item<'a>] {
        &self.0
    }
}

impl<'a> std::ops::IndexMut<usize> for HelpItems<'a> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.0[index]
    }
}

impl<'a> std::ops::Index<usize> for HelpItems<'a> {
    type Output = Item<'a>;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl<P: Leaf, F> Leaf for HelpCallback<P, F> {}

impl<'a> FlagItem<'a> {
    /// Return the help message attached to the flag, if any
    pub fn help(&self) -> Option<&'static str> {
        self.named.help
    }

    /// Return all the names accepted by the flag
    ///
    /// Includes short and long names in the order they were defined.
    pub fn names(&self) -> &[Name<'_>] {
        &self.named.names
    }

    pub(crate) fn write_row(&self, f: &mut impl std::fmt::Write, brief: bool) -> std::fmt::Result {
        write_named_row(f, self.named, None, brief)
    }
}

pub(crate) fn write_text_lines(
    f: &mut impl std::fmt::Write,
    tab: bool,
    text: &str,
) -> std::fmt::Result {
    // Preserve linebreaks followed by a line that starts with a space.
    // Preserve empty lines.
    // Linebreaks are removed otherwise.
    let mut first = true;
    let mut prev_empty = false;
    for line in text.lines() {
        if !first {
            let join = if prev_empty || line.starts_with(' ') || line.is_empty() {
                '\n'
            } else {
                ' '
            };
            f.write_char(join)?;

            if tab && join == '\n' {
                f.write_char('\t')?;
            }
        }
        f.write_str(line)?;

        prev_empty = line.is_empty();
        first = false;
    }
    Ok(())
}

pub(crate) fn write_row_text(
    f: &mut impl std::fmt::Write,
    tab: bool,
    text: &str,
) -> std::fmt::Result {
    write_text_lines(f, tab, text)?;
    f.write_char('\n')
}

pub(crate) fn write_help_text(
    f: &mut impl std::fmt::Write,
    help: Option<&str>,
    brief: bool,
) -> std::fmt::Result {
    f.write_char('\t')?;
    if let Some(mut help) = help {
        if brief {
            help = help.split_once("\n\n").map_or(help, |h| h.0);
        }
        write_text_lines(f, true, help)?;
    }
    Ok(())
}

pub(crate) fn write_env_line(f: &mut impl std::fmt::Write, env: &str) -> std::fmt::Result {
    write!(
        f,
        "\tUses environment variable {STYLE_LITERAL}{env}{STYLE_TEXT}"
    )
}

pub(crate) fn write_named_row(
    f: &mut impl std::fmt::Write,
    named: &crate::Named,
    meta: Option<crate::Metavar>,
    brief: bool,
) -> std::fmt::Result {
    let Some(sl) = named.get_shortlong() else {
        return Ok(());
    };
    write!(f, "{sl:#}")?;
    if let Some(meta) = meta {
        write!(f, "={STYLE_METAVAR}{meta}{STYLE_TEXT}")?;
    }
    write_help_text(f, named.help, brief)?;
    if let Some(env) = named.env.first() {
        f.write_char('\n')?;
        write_env_line(f, env)?;
    }
    Ok(())
}

impl std::fmt::Display for FlagItem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(NAMED)?;
        self.write_row(f, false)
    }
}

impl<'a> ArgItem<'a> {
    /// Return the help message attached to the option, if any
    pub fn help(&self) -> Option<&'static str> {
        self.named.help
    }

    /// Return all the names accepted by the argument
    ///
    /// Includes short and long names in the order they were defined.
    pub fn names(&self) -> &[Name<'_>] {
        &self.named.names
    }

    /// Return the placeholder (metavar) shown for the argument
    pub fn metavar(&self) -> &'static str {
        self.meta.0
    }

    pub(crate) fn write_row(&self, f: &mut impl std::fmt::Write, brief: bool) -> std::fmt::Result {
        write_named_row(f, self.named, Some(self.meta), brief)
    }
}

impl std::fmt::Display for ArgItem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(NAMED)?;
        self.write_row(f, false)
    }
}

impl<'a> PositionalItem<'a> {
    /// Return the help message attached to the positional item, if any
    pub fn help(&self) -> Option<&'a str> {
        self.help
    }

    /// Return the placeholder (metavar) shown for the positional item
    pub fn metavar(&self) -> &'static str {
        self.meta.0
    }

    pub(crate) fn tab_width(&self) -> usize {
        4 + self.meta.width()
    }

    pub(crate) fn write_row(&self, f: &mut impl std::fmt::Write, brief: bool) -> std::fmt::Result {
        write!(f, "    {STYLE_METAVAR}{}{STYLE_TEXT}", self.meta)?;
        write_help_text(f, self.help, brief)
    }
}

impl std::fmt::Display for PositionalItem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(POS)?;
        self.write_row(f, false)
    }
}

impl<'a> CommandItem<'a> {
    /// Return the help message attached to the command, if any
    pub fn help(&self) -> Option<&'a str> {
        self.help
    }

    /// Return command names in the order they were defined
    pub fn names(&self) -> Vec<String> {
        lit_names(self.names)
    }

    /// Collect help entries from the subcommand parser
    pub fn items(&self) -> HelpItems<'a> {
        collect_help_items(self.inner)
    }

    pub(crate) fn tab_width(&self) -> usize {
        crate::visitors::help::lit_name(self.names).col_width()
    }

    pub(crate) fn write_row(&self, f: &mut impl std::fmt::Write, brief: bool) -> std::fmt::Result {
        let name = crate::visitors::help::lit_name(self.names);
        write!(f, "{name:#}")?;
        write_help_text(f, self.help, brief)
    }
}

fn lit_names(names: &[crate::Lit<'static>]) -> Vec<String> {
    names.iter().map(|n| n.to_string()).collect()
}

impl std::fmt::Debug for CommandItem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CommandItem")
            .field("names", &self.names())
            .field("help", &self.help)
            .finish_non_exhaustive()
    }
}

impl std::fmt::Display for CommandItem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(CMD)?;
        self.write_row(f, false)
    }
}

impl<'a> LiteralItem<'a> {
    /// Return the help message attached to the literal, if any
    pub fn help(&self) -> Option<&'a str> {
        self.help
    }

    /// Return literal names in the order they were defined
    pub fn names(&self) -> Vec<String> {
        lit_names(self.names)
    }

    pub(crate) fn tab_width(&self) -> usize {
        crate::visitors::help::lit_name(self.names).col_width()
    }

    pub(crate) fn write_row(&self, f: &mut impl std::fmt::Write, brief: bool) -> std::fmt::Result {
        let name = crate::visitors::help::lit_name(self.names);
        write!(f, "{name:#}")?;
        write_help_text(f, self.help, brief)?;
        if let Some(env) = self.env.first() {
            f.write_char('\n')?;
            write_env_line(f, env)?;
        }
        Ok(())
    }
}

impl std::fmt::Display for LiteralItem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(CMD)?;
        self.write_row(f, false)
    }
}

impl<'a> Visited for NestedItem<'a> {
    fn vi<'c>(&'c self, v: &mut dyn Visitor<'c>) {
        v.item(Item::Nested(*self));
    }
}

impl<'a> NestedItem<'a> {
    /// Collect help entries for the trigger parser
    ///
    /// Depending on the parser - [`Item::Flag`] or [`Item::Literal`]
    pub fn trigger(&self) -> HelpItems<'a> {
        collect_help_items(self.outer)
    }

    /// Collect help entries for the inner nested parser
    pub fn items(&self) -> HelpItems<'a> {
        collect_help_items(self.inner)
    }

    /// Return the combined usage line for the nested parser
    pub fn usage(&self) -> String {
        render_usage(self)
    }
}

fn render_usage(visited: &dyn Visited) -> String {
    let mut u = crate::visitors::usage::Usage::default();
    visited.vi(&mut u);
    let mut result = String::new();
    u.render_to(&mut result);
    result
}

impl std::fmt::Debug for NestedItem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NestedItem").finish_non_exhaustive()
    }
}

struct NestedWriter<'w, 'i> {
    f: &'w mut std::fmt::Formatter<'i>,
    wrote: bool,
    usage: String,
}

impl<'v> Visitor<'v> for NestedWriter<'_, '_> {
    fn option_parser(&mut self, _: &'v Info, _: &'v dyn Visited) {}

    fn item(&mut self, item: Item<'v>) {
        match item {
            Item::Flag(FlagItem { named }) => {
                let Some(sl) = named.get_shortlong() else {
                    return;
                };
                _ = write!(self.f, "{NAMED}{sl:#} {}", self.usage);
                if let Some(help) = named.help {
                    _ = write!(self.f, "\t{help}");
                }
            }
            Item::Command(CommandItem { names, help, .. })
            | Item::Literal(LiteralItem { names, help, .. }) => {
                let name = crate::visitors::help::lit_name(names);
                _ = write!(self.f, "{CMD}{name:#} {}", self.usage);
                if let Some(help) = help {
                    _ = write!(self.f, "\t{help}");
                }
            }
            _ => return,
        }
        self.wrote = true;
        _ = writeln!(self.f);
    }

    fn identify(&self) -> VKind {
        VKind::Help
    }

    fn push_group(&mut self, _: VisitGroup) {}

    fn pop_group(&mut self) {}
}

impl std::fmt::Display for NestedItem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut nw = NestedWriter {
            f,
            wrote: false,
            usage: render_usage(self.inner),
        };
        self.outer.vi(&mut nw);

        let wrote = nw.wrote;
        if !wrote {
            return Ok(());
        }

        let items = self.items();
        let count = items.0.len();
        write!(f, "{SAME}")?;
        for (ix, inner) in items.0.iter().enumerate() {
            write!(f, "{inner}")?;
            if ix + 1 < count {
                writeln!(f)?;
            }
        }
        write!(f, "{END}")?;
        Ok(())
    }
}

impl<'a> SectionItem<'a> {
    /// Return the section title
    pub fn title(&self) -> &'a str {
        self.title
    }

    /// Return the optional section description, if any
    pub fn descr(&self) -> Option<&'a str> {
        self.descr
    }

    /// Collect help entries belonging to the section
    pub fn items(&self) -> HelpItems<'a> {
        collect_help_items(self.inner)
    }
}

impl std::fmt::Debug for SectionItem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SectionItem")
            .field("title", &self.title)
            .field("descr", &self.descr)
            .finish_non_exhaustive()
    }
}

impl std::fmt::Display for SectionItem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{}", Section(self.title))?;
        if let Some(descr) = self.descr {
            f.write_str(descr)?;
        }
        Ok(())
    }
}

impl std::fmt::Display for Item<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Item::Flag(i) => i.fmt(f),
            Item::Arg(i) => i.fmt(f),
            Item::Positional(i) => i.fmt(f),
            Item::Command(i) => i.fmt(f),
            Item::Literal(i) => i.fmt(f),
            Item::Nested(i) => i.fmt(f),
            Item::Section(i) => i.fmt(f),
            Item::Rendered { text } => f.write_str(text),
        }
    }
}

fn collect_help_items<'a>(inner: &'a dyn Visited) -> HelpItems<'a> {
    struct Collector<'a> {
        items: Vec<Item<'a>>,
    }

    impl<'a> Visitor<'a> for Collector<'a> {
        fn option_parser(&mut self, _: &'a Info, inner: &'a dyn Visited) {
            inner.vi(self);
        }

        fn item(&mut self, item: Item<'a>) {
            self.items.push(item);
        }

        fn identify(&self) -> VKind {
            VKind::Help
        }

        fn push_group(&mut self, _: VisitGroup) {}
        fn pop_group(&mut self) {}
    }

    let mut collector = Collector { items: vec![] };
    inner.vi(&mut collector);
    HelpItems(collector.items)
}

impl std::fmt::Display for Section<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{CUSTOM}{H}{}{T}", self.0)
    }
}
