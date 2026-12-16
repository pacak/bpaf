use crate::{
    Ctx, Error, Item, Name, Parser, VKind, Visited, Visitor,
    console_writer::{HEADER as STYLE_HEADER, TEXT as STYLE_TEXT},
    traits::{Leaf, VisitGroup},
    visitors::help::Place,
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
            visitor.item(Item::Rendered { text: self.text });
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
                text: &(self.cb)(items),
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
/// Effectively a `Vec<HelpItem>` but with a few helpers and instances changed:
/// - `Display` instance renders all the items inside unchanged,
///   `.help_callback(|h| format!("{h}"))` is a no-op
/// - [`HelpItems::flag`], etc helpers. return an inner item if it's the only one.
///   Designed to help to change the appearance of a single item while giving
///   access to names and help message.
///
/// [`Display`](std::fmt::Display) formatting with one entry per line.
pub struct HelpItems<'a>(Vec<HelpItem<'a>>);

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
                    [HelpItem::$variant(item)] => Some(item),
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
            [HelpItem::Rendered(text)] => Some(text.as_str()),
            _ => None,
        }
    }
}

impl<'a> IntoIterator for HelpItems<'a> {
    type Item = HelpItem<'a>;

    type IntoIter = <Vec<HelpItem<'a>> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a, 's> IntoIterator for &'s HelpItems<'a> {
    type Item = &'s HelpItem<'a>;

    type IntoIter = std::slice::Iter<'s, HelpItem<'a>>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<'a> AsRef<[HelpItem<'a>]> for HelpItems<'a> {
    fn as_ref(&self) -> &[HelpItem<'a>] {
        &self.0
    }
}

impl<'a> std::ops::IndexMut<usize> for HelpItems<'a> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.0[index]
    }
}

impl<'a> std::ops::Index<usize> for HelpItems<'a> {
    type Output = HelpItem<'a>;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl<P: Leaf, F> Leaf for HelpCallback<P, F> {}

/// Single help entry collected from a parser
///
/// Each variant wraps a specific item type or pre-rendered text.
#[derive(Debug, Clone)]
pub enum HelpItem<'a> {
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
    Nested(NestedItem<'a>),

    /// Custom help section
    Section(SectionItem<'a>),

    /// Pre-rendered help text
    ///
    /// Produced by [`Parser::help_literal`] or [`Parser::help_callback`].
    Rendered(String),
}

/// Help entry for a named flag or switch
///
/// `Display` impl renders it in a usual way
#[derive(Debug, Clone)]
pub struct FlagItem<'a> {
    pub(crate) named: &'a crate::Named,
}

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
}

fn write_help(f: &mut std::fmt::Formatter<'_>, help: Option<&str>) -> std::fmt::Result {
    write!(f, "\t")?;
    if let Some(help) = help {
        write!(f, "{help}")?;
    }
    Ok(())
}

fn write_named_item(
    f: &mut std::fmt::Formatter<'_>,
    named: &crate::Named,
    meta: Option<&crate::Metavar>,
) -> std::fmt::Result {
    write!(f, "{NAMED}")?;
    if let Some(sl) = named.get_shortlong() {
        write!(f, "{sl:#}")?;
        if let Some(meta) = meta {
            write!(f, "={meta}")?;
        }
    }
    write_help(f, named.help)
}

impl std::fmt::Display for FlagItem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write_named_item(f, self.named, None)
    }
}

/// Help entry for a named option that takes a value
///
/// `Display` impl renders it in a usual way
#[derive(Debug, Clone)]
pub struct ArgItem<'a> {
    pub(crate) named: &'a crate::Named,
    pub(crate) meta: crate::Metavar,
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
}

impl std::fmt::Display for ArgItem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write_named_item(f, self.named, Some(&self.meta))
    }
}

/// Help entry for a positional item
///
/// `Display` impl renders it in a usual way
#[derive(Debug, Clone)]
pub struct PositionalItem<'a> {
    pub(crate) meta: crate::Metavar,
    pub(crate) help: Option<&'a str>,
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
}

impl std::fmt::Display for PositionalItem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{POS}    {}", self.meta)?;
        write_help(f, self.help)
    }
}

/// Help entry for a subcommand
///
/// Represents a command parser with its names, help message, and nested help
/// entries for the parser attached to the subcommand.
///
/// `Display` impl renders it in a usual way
#[derive(Clone)]
pub struct CommandItem<'a> {
    pub(crate) names: &'a [crate::Lit<'static>],
    pub(crate) help: Option<&'a str>,
    pub(crate) inner: &'a dyn Visited,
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
        write!(f, "{CMD}")?;
        let name = self.names().join(", ");
        write!(f, "    {name}")?;
        write_help(f, self.help)
    }
}

/// Help entry for a literal argument
///
/// `Display` impl renders it in a usual way
#[derive(Clone, Debug)]
pub struct LiteralItem<'a> {
    pub(crate) names: &'a [crate::Lit<'static>],
    pub(crate) help: Option<&'a str>,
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
}

impl std::fmt::Display for LiteralItem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use crate::visitors::ShortLong;
        write!(f, "{CMD}    ")?;
        match crate::visitors::help::lit_name(self.names).0 {
            ShortLong::Short(s) => write!(f, "{s}")?,
            ShortLong::Long(l) => write!(f, "{l}")?,
            ShortLong::Both(s, l) => write!(f, "{l}, {s}")?,
        }
        if let Some(help) = self.help {
            write!(f, "\t{help}")?;
        }
        Ok(())
    }
}

/// Help entry for a nested parser
#[derive(Clone)]
pub struct NestedItem<'a> {
    pub(crate) outer: &'a dyn Visited,
    pub(crate) inner: &'a dyn Visited,
}

impl<'a> Visited for NestedItem<'a> {
    fn vi<'c>(&'c self, v: &mut dyn Visitor<'c>) {
        v.item(Item::Nested {
            outer: self.outer,
            inner: self.inner,
        });
    }
}

impl<'a> NestedItem<'a> {
    /// Collect help entries for the trigger parser
    ///
    /// Depending on the parser - [`HelpItem::Flag`] or [`HelpItem::Literal`]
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

impl Visitor<'_> for NestedWriter<'_, '_> {
    fn item<'t>(&mut self, item: Item<'_, 't>) {
        match item {
            Item::Flag { named } => {
                let Some(sl) = named.get_shortlong() else {
                    return;
                };
                _ = write!(self.f, "{NAMED}{sl:#} {}", self.usage);
                if let Some(help) = named.help {
                    _ = write!(self.f, "\t{help}");
                }
            }
            Item::Command { names, help, .. } | Item::Literal { names, help, .. } => {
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

/// Help entry for a custom help section
///
/// Represents a group of help entries with a title and optional description,
/// created with the `group_help` API.
#[derive(Clone)]
pub struct SectionItem<'a> {
    pub(crate) title: &'a str,
    pub(crate) descr: Option<&'a str>,
    pub(crate) inner: &'a dyn Visited,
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

impl std::fmt::Display for HelpItem<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HelpItem::Flag(i) => i.fmt(f),
            HelpItem::Arg(i) => i.fmt(f),
            HelpItem::Positional(i) => i.fmt(f),
            HelpItem::Command(i) => i.fmt(f),
            HelpItem::Literal(i) => i.fmt(f),
            HelpItem::Nested(i) => i.fmt(f),
            HelpItem::Section(i) => i.fmt(f),
            HelpItem::Rendered(i) => i.fmt(f),
        }
    }
}

fn collect_help_items<'a>(inner: &'a dyn Visited) -> HelpItems<'a> {
    struct Collector<'a> {
        items: Vec<HelpItem<'a>>,
    }

    impl<'a> Visitor<'a> for Collector<'a> {
        fn item<'t>(&mut self, item: Item<'a, 't>) {
            match item {
                Item::OptionParser { .. } => {
                    panic!("HelpMap collector encountered Item::OptionParser")
                }
                Item::Flag { named } => {
                    self.items.push(HelpItem::Flag(FlagItem { named }));
                }
                Item::Arg { named, meta } => {
                    self.items.push(HelpItem::Arg(ArgItem { named, meta }));
                }
                Item::Positional {
                    meta,
                    help,
                    strict: _,
                } => {
                    self.items
                        .push(HelpItem::Positional(PositionalItem { meta, help }));
                }
                Item::Command { names, help, inner } => {
                    self.items
                        .push(HelpItem::Command(CommandItem { names, help, inner }));
                }
                Item::Literal { names, help, .. } => {
                    self.items
                        .push(HelpItem::Literal(LiteralItem { names, help }));
                }
                Item::Nested { outer, inner } => {
                    self.items
                        .push(HelpItem::Nested(NestedItem { outer, inner }));
                }
                Item::Section {
                    title,
                    descr,
                    inner,
                } => {
                    self.items.push(HelpItem::Section(SectionItem {
                        title,
                        descr,
                        inner,
                    }));
                }
                Item::Rendered { text } => {
                    self.items.push(HelpItem::Rendered(text.to_string()));
                }
            }
        }

        fn identify(&self) -> VKind {
            VKind::Custom
        }

        fn push_group(&mut self, _: VisitGroup) {}
        fn pop_group(&mut self) {}
    }

    let mut collector = Collector { items: vec![] };
    inner.vi(&mut collector);
    HelpItems(collector.items)
}

/// Display helper that emits a custom section header
///
/// Writes a section title in the same format used for [`SectionItem`] so custom
/// help callbacks can introduce their own sections.
pub struct Section<'a>(
    /// Section title text
    pub &'a str,
);

impl std::fmt::Display for Section<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{CUSTOM}{H}{}{T}", self.0)
    }
}
