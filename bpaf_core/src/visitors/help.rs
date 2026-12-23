//! Overall rendering takes 2 stages:
//! 1. collect info from the visitor. At this point we don't know what the tabstop is
//!    so can't really render it into the final version. Info is collected into
//!    strings: one per section group (named/pos/commands/global/sections).
//!    Plus descr/header/footer.
//! 2. convert it to final version with tabs expanded into spaces and colors applied
//!
//! Text is separated with tab symbols into 3 virtual columns, 2 tabs.
//! 1st column - description and header text. Can grow up to MAX_WIDTH, obeys newline separation
//! 2nd column - flags with metavars. On rows with them 1st column must be empty (insert an \n if
//! it isn't) and contents are padded with 4 spaces, it's width, as long as it is under MAX_TAB
//! sets the tabstop, does not obey newline separation rules.
//! 3rd column - starts after the tabstop.

use super::ShortLong;
use crate::{
    BoxParser, Item, VKind, Visited,
    console_writer::{
        HEADER as H, LITERAL as L, MAX_TAB, METAVAR as M, Styled, TEXT as T, char_width,
    },
    info::Info,
    miniansi::Frag,
    visitors::{
        ArgItem, CommandItem, FlagItem, LiteralItem, NestedItem, PositionalItem, SectionItem,
    },
    visitors::{VisitGroup, Visitor, usage::render_usage},
};

impl<'a> Help<'a> {
    fn new(path: &'a str, detailed: crate::Help) -> Help<'a> {
        Help {
            path,
            detailed,
            ..Help::default()
        }
    }

    fn render(mut self) -> Styled {
        self.prepare_output();
        Styled {
            raw: self.output,
            tab: self.max_tab + 2,
        }
    }
}

struct GlobalOnly<'h> {
    help: Help<'h>,
    stack: Vec<VisitGroup>,
    global: usize,
}
impl<'h> GlobalOnly<'h> {
    fn new(help: Help<'h>) -> Self {
        Self {
            help,
            stack: Vec::new(),
            global: 0,
        }
    }
}

impl<'a> Visitor<'a> for GlobalOnly<'a> {
    fn option_parser(&mut self, info: &'a Info, inner: &'a dyn Visited) {
        if self.global > 0 {
            self.help.option_parser(info, inner);
        }
        inner.vi(self);
    }

    fn item(&mut self, item: Item<'a>) {
        let inner = match &item {
            Item::Command(command) => Some(command.inner),
            _ => None,
        };
        if self.global > 0 {
            self.help.item(item);
        }
        if let Some(inner) = inner {
            inner.vi(self);
        }
    }

    fn identify(&self) -> VKind {
        self.help.identify()
    }

    fn push_group(&mut self, group: VisitGroup) {
        if group == VisitGroup::Global {
            self.global += 1;
        }
        self.stack.push(group);
        if self.global > 0 {
            self.help.push_group(group);
        }
    }

    fn pop_group(&mut self) {
        if self.global > 0 {
            self.help.pop_group();
        }
        let group = self.stack.pop().unwrap();
        if group == VisitGroup::Global {
            self.global -= 1;
        }
    }
}

impl crate::RawCtx<'_> {
    pub(crate) fn render_help(&self, detailed: crate::Help) -> crate::error::ParseFailure {
        let h = Help::new(&self.path, detailed);
        let mut g = GlobalOnly::new(h);
        for p in self.shared.parsers.borrow().iter() {
            p.vi(&mut g);
        }
        self.visited.vi(&mut g.help);
        self.shared.help.vi(&mut g.help);
        crate::error::ParseFailure::Stdout(g.help.render())
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub(crate) struct Lit<'a>(pub(crate) ShortLong<'a>);

impl std::fmt::Display for Lit<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if f.alternate() {
            write!(f, "    ")?;
        }
        match self.0 {
            ShortLong::Short(s) => write!(f, "{L}{s}{T}"),
            ShortLong::Long(l) => write!(f, "{L}{l}{T}"),
            ShortLong::Both(s, l) => write!(f, "{L}{l}{T}, {L}{s}{T}"),
        }
    }
}

impl Lit<'_> {
    pub(crate) fn col_width(&self) -> usize {
        4 + match self.0 {
            ShortLong::Short(_) => 1,
            ShortLong::Long(l) => char_width(l),
            ShortLong::Both(_, l) => char_width(l) + 3,
        }
    }
}

impl std::fmt::Display for ShortLong<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if f.alternate() {
            match self {
                ShortLong::Short(s) => write!(f, "    {L}-{s}{T}"),
                ShortLong::Long(l) => write!(f, "        {L}--{l}{T}"),
                ShortLong::Both(s, l) => write!(f, "    {L}-{s}{T}, {L}--{l}{T}"),
            }
        } else {
            match self {
                ShortLong::Short(s) => write!(f, "{L}-{s}{T}"),
                ShortLong::Long(l) => write!(f, "{L}--{l}{T}"),
                ShortLong::Both(s, l) => write!(f, "{L}-{s}{T}, {L}--{l}{T}"),
            }
        }
    }
}

// TODO - dedup
pub(crate) fn lit_name<'a>(names: &'a [crate::Lit<'a>]) -> Lit<'a> {
    let mut short = None;
    let mut long = None;
    for n in names {
        match &n.0 {
            crate::Name::Short(s) => short = short.or(Some(s)),
            crate::Name::Long(l) => long = long.or(Some(l)),
        }
    }
    Lit(match (short, long) {
        (None, None) => panic!("must have a single name"),
        (None, Some(l)) => ShortLong::Long(l),
        (Some(s), None) => ShortLong::Short(*s),
        (Some(s), Some(l)) => ShortLong::Both(*s, l),
    })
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
    write!(f, "\tUses environment variable {L}{env}{T}")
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
        write!(f, "={M}{meta}{T}")?;
    }
    write_help_text(f, named.help, brief)?;
    if let Some(env) = named.env.first() {
        f.write_char('\n')?;
        write_env_line(f, env)?;
    }
    Ok(())
}

fn named_tab_width(named: &crate::Named, meta: Option<crate::Metavar>) -> Option<usize> {
    let sl = named.get_shortlong()?;
    Some(sl.col_width() + meta.map_or(0, |m| 1 + m.width()))
}

impl<'a> FlagItem<'a> {
    pub(crate) fn write_row(&self, f: &mut impl std::fmt::Write, brief: bool) -> std::fmt::Result {
        write_named_row(f, self.named, None, brief)
    }
}

impl<'a> ArgItem<'a> {
    pub(crate) fn write_row(&self, f: &mut impl std::fmt::Write, brief: bool) -> std::fmt::Result {
        write_named_row(f, self.named, Some(self.meta), brief)
    }
}

impl<'a> PositionalItem<'a> {
    pub(crate) fn tab_width(&self) -> usize {
        4 + self.meta.width()
    }

    pub(crate) fn write_row(&self, f: &mut impl std::fmt::Write, brief: bool) -> std::fmt::Result {
        write!(f, "    {M}{}{T}", self.meta)?;
        write_help_text(f, self.help, brief)
    }
}

impl<'a> CommandItem<'a> {
    pub(crate) fn tab_width(&self) -> usize {
        lit_name(self.names).col_width()
    }

    pub(crate) fn write_row(&self, f: &mut impl std::fmt::Write, brief: bool) -> std::fmt::Result {
        let name = lit_name(self.names);
        write!(f, "{name:#}")?;
        write_help_text(f, self.help, brief)
    }
}

impl<'a> LiteralItem<'a> {
    pub(crate) fn tab_width(&self) -> usize {
        lit_name(self.names).col_width()
    }

    pub(crate) fn write_row(&self, f: &mut impl std::fmt::Write, brief: bool) -> std::fmt::Result {
        let name = lit_name(self.names);
        write!(f, "{name:#}")?;
        write_help_text(f, self.help, brief)?;
        if let Some(env) = self.env.first() {
            f.write_char('\n')?;
            write_env_line(f, env)?;
        }
        Ok(())
    }
}

#[cfg_attr(test, derive(Eq, PartialEq))]
#[derive(Default, Debug, Clone, Copy)]
pub enum Place {
    Named,
    Pos,
    Command,
    Section,
    Global,
    Descr,
    Usage,
    Header,
    #[default]
    Footer,
}

pub(crate) fn write_section_header(
    f: &mut impl std::fmt::Write,
    marker: Option<&str>,
    title: &str,
) -> std::fmt::Result {
    if let Some(marker) = marker {
        f.write_str(marker)?;
    }
    writeln!(f, "{H}{title}{T}")
}

#[cfg_attr(test, derive(Eq, PartialEq))]
#[derive(Debug, Copy, Clone)]
pub(crate) enum Block {
    Start(Place),
    EndSection,
    /// Open a section without adjusting the place. Needed for the nested parser
    Same,
}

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

/// Collected help sections ready for rendering into different formats.
#[derive(Debug, Clone)]
pub(crate) struct HelpSections {
    pub(crate) named: String,
    pub(crate) pos: String,
    pub(crate) commands: String,
    pub(crate) sections: String,
    pub(crate) global: String,
    pub(crate) usage: String,
    pub(crate) descr: String,
    pub(crate) header: String,
    pub(crate) footer: String,
}

impl HelpSections {
    pub(crate) fn collect(
        parser: &dyn Visited,
        help: &BoxParser<crate::help::Help>,
        path: &str,
    ) -> Self {
        let mut h = Help::new(path, crate::Help::Full);
        parser.vi(&mut h);
        help.vi(&mut h);
        HelpSections {
            named: h.named,
            pos: h.pos,
            commands: h.commands,
            sections: h.sections,
            global: h.global,
            usage: h.usage,
            descr: h.descr,
            header: h.header,
            footer: h.footer_buf,
        }
    }
}

#[cfg_attr(test, derive(Eq, PartialEq))]
#[derive(Debug, Default)]
struct Help<'a> {
    path: &'a str,
    place: Place,
    /// Nesting depth for Section/Nested contexts; place is only updated when depth == 0
    depth: usize,
    in_global: usize,

    /// All the nonstandard sections, can be empty
    sections: String,

    /// Default sections
    named: String,
    pos: String,
    commands: String,
    global: String,
    /// Maximum seen tab slice (under the limit)
    max_tab: usize,

    detailed: crate::Help,

    output: String,
    usage: String,
    descr: String,
    header: String,
    footer_buf: String,
}

impl Help<'_> {
    fn buf(&self) -> &str {
        match self.place {
            Place::Named => &self.named,
            Place::Pos => &self.pos,
            Place::Command => &self.commands,
            Place::Section => &self.sections,
            Place::Global => &self.global,
            Place::Descr => &self.descr,
            Place::Usage => &self.usage,
            Place::Header => &self.header,
            Place::Footer => &self.footer_buf,
        }
    }

    fn mut_buf(&mut self) -> &mut String {
        match self.place {
            Place::Named => &mut self.named,
            Place::Pos => &mut self.pos,
            Place::Command => &mut self.commands,
            Place::Section => &mut self.sections,
            Place::Global => &mut self.global,
            Place::Descr => &mut self.descr,
            Place::Usage => &mut self.usage,
            Place::Header => &mut self.header,
            Place::Footer => &mut self.footer_buf,
        }
    }
}

impl<'a> Visitor<'a> for Help<'a> {
    fn option_parser(&mut self, info: &'a Info, inner: &'a dyn Visited) {
        use std::fmt::Write as _;

        if let Some(descr) = info.descr {
            self.place = Place::Descr;
            self.copy_text(false, descr);
        }
        self.place = Place::Usage;
        if let Some(usage) = info.usage {
            self.usage.push_str(usage);
        } else {
            if !self.path.is_empty() {
                for seg in self.path.split(' ') {
                    _ = write!(self.usage, "{L}{seg}{T} ");
                }
            }
            self.usage.push_str(&render_usage(inner));
            self.usage.truncate(self.usage.trim_end().len());
        }
        if let Some(header) = info.header {
            self.place = Place::Header;
            self.copy_text(false, header);
        }
        if let Some(footer) = info.footer {
            self.place = Place::Footer;
            self.copy_text(false, footer);
        }
        self.place = Place::Footer;
        inner.vi(self);
    }

    fn item(&mut self, item: Item<'a>) {
        self.update_place(&item);
        match item {
            Item::Flag(FlagItem { named }) => self.write_named_item(named, None),
            Item::Arg(ArgItem { named, meta }) => self.write_named_item(named, Some(meta)),
            Item::Positional(item) => {
                let brief = self.detailed == crate::Help::Brief;
                item.write_row(self.mut_buf(), brief).unwrap();
                self.mut_buf().push('\n');
                self.track_tab(item.tab_width());
            }
            Item::Command(item) => {
                let brief = self.detailed == crate::Help::Brief;
                item.write_row(self.mut_buf(), brief).unwrap();
                self.mut_buf().push('\n');
                self.track_tab(item.tab_width());
            }
            Item::Literal(item) => {
                let brief = self.detailed == crate::Help::Brief;
                item.write_row(self.mut_buf(), brief).unwrap();
                self.mut_buf().push('\n');
                self.track_tab(item.tab_width());
            }
            Item::Nested(NestedItem { outer, inner }) => {
                let Some(trigger) = collect_nest_trigger(outer) else {
                    return;
                };
                let before = self.mut_buf().len();
                _ = write_nest_prefix(self.mut_buf(), &trigger, &render_usage(inner));
                let brief = self.detailed == crate::Help::Brief;
                if trigger.has_help() {
                    self.track_tab(self.written_chars_since(before));
                }
                write_nest_help(self.mut_buf(), &trigger, brief).unwrap();
                self.mut_buf().push('\n');

                self.depth += 1;
                inner.vi(self);
                self.depth -= 1;
            }
            Item::Section(SectionItem {
                title,
                descr,
                inner,
            }) => {
                if self.depth == 0 {
                    _ = write_section_header(&mut self.sections, None, title);
                    if let Some(descr) = descr {
                        _ = write_row_text(&mut self.sections, false, descr);
                    }
                    self.place = Place::Section;
                }
                self.depth += 1;
                inner.vi(self);
                self.depth -= 1;
            }
            Item::Rendered { text } => {
                let depth = self.depth;
                for frag in crate::miniansi::split::<Block>(text.as_ref()) {
                    match frag {
                        Frag::Code(Block::Start(Place::Section)) => {
                            if self.depth == 0 {
                                self.place = Place::Section;
                            }
                            self.depth += 1;
                        }
                        Frag::Code(Block::Same) => {
                            self.depth += 1;
                        }
                        Frag::Code(Block::EndSection) => {
                            self.depth -= 1;
                        }
                        Frag::Code(Block::Start(p)) => {
                            if self.depth == 0 {
                                self.place = p;
                            }
                        }
                        Frag::Str("\n") => {
                            // Nested item wraps the inner parser in Block::Same..Block::EndSection
                            // then, if you write it as usual with writeln!(), you'll get
                            // "{END}\n{NEXT}" which shows u p as an extra empty line in the
                            // help output.
                            //
                            // Threfore we ignore empty lines between sections...
                            //
                            // I don't like it.
                        }
                        Frag::Str(s) => {
                            let buf = self.mut_buf();
                            if !(buf.ends_with('\n') || buf.is_empty()) {
                                buf.push('\n');
                            }
                            for line in s.lines() {
                                if let Some((key, _)) = line.split_once('\t') {
                                    self.track_tab(crate::miniansi::text_len(key));
                                }
                            }
                            let buf = self.mut_buf();

                            buf.push_str(s);
                            if !buf.ends_with('\n') {
                                buf.push('\n');
                            }
                        }
                    }
                }
                self.depth = depth;
            }
        }
    }

    fn push_group(&mut self, group: VisitGroup) {
        if matches!(group, VisitGroup::Global) {
            self.in_global += 1;
        }
    }

    fn pop_group(&mut self) {
        if self.in_global > 0 {
            self.in_global -= 1;
        }
    }

    fn identify(&self) -> VKind {
        VKind::Help
    }
}

enum NestName<'a> {
    Named(ShortLong<'a>),
    Literal(Lit<'a>),
}

impl std::fmt::Display for NestName<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NestName::Named(name) => write!(f, "{name:#}"),
            NestName::Literal(name) => write!(f, "{name:#}"),
        }
    }
}

pub(crate) struct NestTrigger<'a> {
    name: NestName<'a>,
    help: Option<&'a str>,
    env: Option<&'a str>,
}

impl NestTrigger<'_> {
    pub(crate) fn marker(&self) -> &'static str {
        match self.name {
            NestName::Named(_) => NAMED,
            NestName::Literal(_) => CMD,
        }
    }

    fn has_help(&self) -> bool {
        self.help.is_some()
    }
}

pub(crate) fn collect_nest_trigger<'a>(outer: &'a dyn Visited) -> Option<NestTrigger<'a>> {
    struct TriggerCollector<'a> {
        trigger: Option<NestTrigger<'a>>,
    }

    impl<'a> Visitor<'a> for TriggerCollector<'a> {
        fn option_parser(&mut self, _: &'a Info, _: &'a dyn Visited) {}

        fn item(&mut self, item: Item<'a>) {
            if self.trigger.is_some() {
                return;
            }
            self.trigger = match item {
                Item::Flag(FlagItem { named }) => named.get_shortlong().map(|name| NestTrigger {
                    name: NestName::Named(name),
                    help: named.help,
                    env: named.env.first().copied(),
                }),
                Item::Command(CommandItem { names, help, .. }) => Some(NestTrigger {
                    name: NestName::Literal(lit_name(names)),
                    help,
                    env: None,
                }),
                Item::Literal(LiteralItem { names, help, env }) => Some(NestTrigger {
                    name: NestName::Literal(lit_name(names)),
                    help,
                    env: env.first().copied(),
                }),
                _ => return,
            };
        }

        fn identify(&self) -> VKind {
            VKind::Help
        }

        fn push_group(&mut self, _: VisitGroup) {}
        fn pop_group(&mut self) {}
    }

    let mut collector = TriggerCollector { trigger: None };
    outer.vi(&mut collector);
    collector.trigger
}

pub(crate) fn write_nest_prefix(
    f: &mut impl std::fmt::Write,
    trigger: &NestTrigger<'_>,
    usage: &str,
) -> std::fmt::Result {
    write!(f, "{:#} {usage}", trigger.name)
}

pub(crate) fn write_nest_help(
    f: &mut impl std::fmt::Write,
    trigger: &NestTrigger<'_>,
    brief: bool,
) -> std::fmt::Result {
    if trigger.help.is_some() {
        write_help_text(f, trigger.help, brief)?;
    }
    if let Some(env) = trigger.env {
        f.write_char('\n')?;
        write_env_line(f, env)?;
    }
    Ok(())
}

impl<'a> Help<'a> {
    /// Check if tab width needs to be updated to account for `width`
    ///
    /// Width must be of the name/meta itself with no outer padding added.
    /// It can include inner spaces for nested usage, etc.
    fn track_tab(&mut self, width: usize) {
        if width <= MAX_TAB {
            self.max_tab = self.max_tab.max(width);
        }
    }

    fn write_named_item(&mut self, named: &crate::Named, meta: Option<crate::Metavar>) {
        let Some(width) = named_tab_width(named, meta) else {
            return;
        };
        let brief = self.detailed == crate::Help::Brief;
        write_named_row(self.mut_buf(), named, meta, brief).unwrap();
        self.mut_buf().push('\n');
        self.track_tab(width);
    }

    fn update_place(&mut self, item: &Item<'a>) {
        struct GetPlace {
            place: Place,
        }
        impl<'v> Visitor<'v> for GetPlace {
            fn option_parser(&mut self, _: &'v Info, _: &'v dyn Visited) {}

            fn item(&mut self, item: Item<'v>) {
                self.place = match item {
                    Item::Flag(_) | Item::Arg(_) => Place::Named,
                    Item::Command(_) | Item::Literal(_) => Place::Command,
                    Item::Positional(_) => Place::Pos,
                    _ => return,
                }
            }

            fn identify(&self) -> VKind {
                VKind::Help
            }

            fn push_group(&mut self, _: VisitGroup) {}

            fn pop_group(&mut self) {}
        }

        if self.depth == 0 {
            self.place = match item {
                _ if self.in_global > 0 => Place::Global,
                Item::Flag(_) | Item::Arg(_) => Place::Named,
                Item::Positional(_) => Place::Pos,
                Item::Command(_) | Item::Literal(_) => Place::Command,
                Item::Nested(NestedItem { outer, .. }) => {
                    let mut gp = GetPlace { place: self.place };
                    outer.vi(&mut gp);
                    gp.place
                }
                _ => self.place,
            };
        }
    }

    fn copy_text(&mut self, tab: bool, text: &str) {
        write_row_text(self.mut_buf(), tab, text).unwrap();
    }

    fn written_chars_since(&self, before: usize) -> usize {
        let written = &self.buf()[before..];
        crate::miniansi::text_len(written)
    }

    fn prepare_output(&mut self) {
        use std::fmt::Write as _;
        if !self.descr.is_empty() {
            self.output.push_str(&self.descr);
            self.output.push('\n');
        }

        if !self.usage.is_empty() {
            // with generated usage there won't be a '\n' at the end, but
            // writing directly to section will add it.
            let usage = self.usage.trim_end();
            _ = writeln!(self.output, "Usage: {usage}");
        }

        if !self.header.is_empty() {
            self.output.push('\n');
            self.output.push_str(&self.header);
        }

        add_heading(&mut self.output, "Available positional items:", &self.pos);
        if !self.sections.is_empty() {
            self.output.push('\n');
            self.output.push_str(&self.sections);
        }
        add_heading(&mut self.output, "Available options:", &self.named);
        add_heading(&mut self.output, "Available commands:", &self.commands);
        add_heading(&mut self.output, "Global options:", &self.global);

        if !self.footer_buf.is_empty() {
            self.output.push('\n');
            self.output.push_str(&self.footer_buf);
        }
    }
}

fn add_heading(output: &mut String, heading: &str, body: &str) {
    use std::fmt::Write as _;
    if !body.is_empty() {
        output.push('\n');
        _ = writeln!(output, "{H}{heading}{T}");
        output.push_str(body);
    }
}

#[cfg(test)]
mod tests {
    use super::{Lit, ShortLong};

    #[test]
    fn width_helpers_match_display() {
        let width = crate::miniansi::text_len;

        for sl in [
            ShortLong::Short('a'),
            ShortLong::Long("alpha"),
            ShortLong::Both('a', "alpha"),
        ] {
            assert_eq!(sl.col_width(), width(&format!("{sl:#}")));
        }

        for shortlong in [
            ShortLong::Short('a'),
            ShortLong::Long("alpha"),
            ShortLong::Both('a', "alpha"),
        ] {
            let lit = Lit(shortlong);
            assert_eq!(lit.col_width(), width(&format!("{lit:#}")));
        }

        for meta in ["A", "ARG", "all|es5|none", "NUMBER-1", "λ"] {
            let meta = crate::Metavar(meta);
            assert_eq!(meta.width(), width(&format!("{meta}")));
        }
    }
}
