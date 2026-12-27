use std::borrow::Cow;

use crate::{
    Item, Metavar, Named, VKind, VisitGroup, Visited, Visitor,
    info::Info,
    visitors::{
        ArgItem, FlagItem, LiteralItem, NestedItem, PositionalItem, SectionItem, ShortLong,
    },
};

#[derive(Debug, Default)]
pub struct Usage<'a> {
    events: Vec<Event<'a>>,
    group_start: Vec<usize>,
}

impl Usage<'_> {
    pub(crate) fn render_to(&self, mut out: &mut String) {
        use std::fmt::Write as _;

        use crate::console_writer::{LITERAL as L, METAVAR as M, TEXT as T};
        // separator goes in front of group opening tags and in front of items, unless
        // this is a first group/item in a group or a line
        let mut first = true;
        let mut stack = Vec::<Group>::new();
        let mut sep = " ";
        // Don't draw parens around top a top level product
        let events = match self.events.first() {
            Some(Event::Group(Group {
                group: VisitGroup::Prod,
                optional: false,
                ..
            })) => &self.events[1..self.events.len() - 1],
            _ => &self.events,
        };

        let mut wrote_strict_this_prod = false;
        for event in events.iter() {
            match event {
                Event::BraceOpen => {
                    if !first {
                        out.push(' ');
                    }
                    out.push('{');
                    first = true;
                }
                Event::BraceClose => {
                    out.push('}');
                }
                Event::Put(put) => {
                    if !first {
                        out.push_str(sep);
                    }
                    first = false;
                    match put {
                        Put::Named { name, meta } => {
                            _ = match name {
                                ShortOrLong::Short(s) => write!(&mut out, "{L}-{s}{T}"),
                                ShortOrLong::Long(l) => write!(&mut out, "{L}--{l}{T}"),
                            };
                            if let Some(meta) = meta {
                                _ = write!(&mut out, "={M}{meta}{T}");
                            }
                        }
                        Put::Pos { meta, strict } => {
                            if *strict && !wrote_strict_this_prod {
                                _ = write!(&mut out, "-- {M}{meta}{T}");
                                wrote_strict_this_prod = true;
                            } else {
                                _ = write!(&mut out, "{M}{meta}{T}");
                            }
                        }
                        Put::Command => {
                            _ = write!(&mut out, "{M}COMMAND{T} ...");
                        }
                        Put::Literal { name } => match name {
                            ShortOrLong::Short(s) => _ = write!(&mut out, "{L}{s}{T}"),
                            ShortOrLong::Long(l) => _ = write!(&mut out, "{L}{l}{T}"),
                        },
                        Put::Text { text } => {
                            out.push_str(text);
                        }
                    }
                }
                Event::Group(g) => {
                    match g.group {
                        VisitGroup::Many => {
                            debug_assert!(g.children <= 1, "Many should be a product");
                        }
                        VisitGroup::Prod => {
                            if !first {
                                out.push_str(sep);
                            }
                            if g.visible {
                                out.push(if g.optional { '[' } else { '(' });
                            }
                            first = true;
                        }
                        _ => {
                            if let Some(ch) = g.open_char() {
                                if !first {
                                    out.push_str(sep);
                                }
                                out.push(ch);
                                first = true;
                            }
                        }
                    }
                    stack.push(*g);
                    sep = get_sep(&stack);
                }
                Event::Pop => {
                    use VisitGroup as VG;

                    let g = stack.pop().unwrap();

                    match g.group {
                        VG::Many => {
                            if g.children > 1 {
                                out.push(')');
                            }
                            out.push_str("...");
                        }
                        VG::Prod => {
                            wrote_strict_this_prod = false;
                            if let Some(ch) = g.close_char() {
                                out.push(ch);
                            }
                        }
                        _ => {
                            if let Some(ch) = g.close_char() {
                                out.push(ch);
                            }
                        }
                    }
                    sep = get_sep(&stack);
                }
            }
        }
    }

    fn siblings_mut(&mut self) -> Option<&mut usize> {
        let offset = *self.group_start.last()?;
        match self.events.get_mut(offset)? {
            Event::Group(g) => Some(&mut g.children),
            _ => None,
        }
    }
}

fn get_sep(stack: &[Group]) -> &'static str {
    stack
        .iter()
        .rev()
        .find_map(|g| match g.group {
            VisitGroup::Many | VisitGroup::Optional | VisitGroup::Global => None,
            VisitGroup::Prod => Some(" "),
            VisitGroup::Sum => Some(" | "),
        })
        .unwrap_or(" ")
}

pub(crate) fn render_usage(visited: &dyn Visited) -> String {
    let mut usage = Usage::default();
    visited.visit(&mut usage);
    let mut result = String::new();
    usage.render_to(&mut result);
    result
}

impl<'a> Visitor<'a> for Usage<'a> {
    fn option_parser(&mut self, _: &'a Info, inner: &'a dyn Visited) {
        if let Some(siblings) = self.siblings_mut() {
            *siblings += 1;
        }
        inner.visit(self);
    }

    fn item(&mut self, item: Item<'a>) {
        if let Some(siblings) = self.siblings_mut() {
            *siblings += 1;
        }
        let put: Put<'a> = match item {
            Item::Flag(FlagItem { named }) => match ShortOrLong::from_named(named) {
                Some(name) => Put::Named { name, meta: None },
                None => return,
            },
            Item::Arg(ArgItem { named, meta }) => match ShortOrLong::from_named(named) {
                Some(name) => Put::Named {
                    name,
                    meta: Some(meta),
                },
                None => return,
            },
            Item::Positional(PositionalItem {
                meta,
                help: _,
                strict,
            }) => Put::Pos { meta, strict },
            Item::Command(_) => Put::Command,
            Item::Literal(LiteralItem { names, .. }) => match ShortOrLong::from_lits(names) {
                Some(name) => Put::Literal { name },
                None => return,
            },
            Item::Nested(NestedItem { outer, inner }) => {
                let before = self.events.len();
                let mut vn = VisitNest {
                    events: &mut self.events,
                };
                crate::Visited::visit(outer, &mut vn);
                if before == self.events.len()
                    || self
                        .events
                        .last()
                        .is_some_and(|c| matches!(c, Event::Put(Put::Command)))
                {
                    return;
                }
                let mut u = Usage::default();
                inner.visit(&mut u);
                // Force product-style rendering at the top level inside nested:
                // replace the outermost Sum with Prod (inner Sums stay intact)
                if let Some(Event::Group(g)) = u.events.first_mut()
                    && g.group == VisitGroup::Sum
                {
                    g.group = VisitGroup::Prod;
                }
                let mut inner_usage = String::new();
                u.render_to(&mut inner_usage);
                if !inner_usage.is_empty() {
                    self.events.push(Event::BraceOpen);
                    self.events.push(Event::Put(Put::Text {
                        text: Cow::Owned(inner_usage),
                    }));
                    self.events.push(Event::BraceClose);
                }
                return;
            }
            Item::Section(SectionItem { inner, .. }) => {
                // Section (group_help) is transparent for usage, undo the sibling count increment
                if let Some(siblings) = self.siblings_mut() {
                    *siblings -= 1;
                }
                inner.visit(self);
                return;
            }
            Item::Rendered { text } => Put::Text { text },
        };
        self.events.push(Event::Put(put))
    }

    fn identify(&self) -> crate::VKind {
        VKind::Usage
    }

    fn push_group(&mut self, group: VisitGroup) {
        if let Some(siblings) = self.siblings_mut() {
            *siblings += 1;
        }
        self.group_start.push(self.events.len());
        let mut g = Group {
            group,
            children: 0,
            optional: false,
            visible: true,
        };
        if let Some(Event::Group(parent)) = self.events.last() {
            use VisitGroup as VG;
            #[expect(clippy::single_match, reason = "I expect to add more rules")]
            match (parent.group, g.group) {
                (VG::Optional, VG::Many) => {
                    g.optional = true;
                }
                _ => {}
            }
        }
        self.events.push(Event::Group(g));
    }

    // rules:
    // 1. Option is dropped from children of Sum and placed on Sum itself
    // 2. Anything with no children is dropped, parent qty is reduced
    // 3. Prod and Sum tags with one item are dropped
    // 4. Prod (Sum) nested immediately into Prod (Sum) is dropped
    // 5. Retain only one command per sum or prod
    // 6. replace Optional Prod (Sum) with Prod (Sum) { optional: true }
    // 7. replace Optional of Optional with a single optional layer
    //
    // Many and Optional can have only one child.

    fn pop_group(&mut self) {
        use VisitGroup as VG;
        let open = self.group_start.pop().expect("Unbalanced groups!");

        // remove all but the first command from a SUM - otherwise
        // they will be displayed as "COMMAND | COMMAND | COMMAND ... " which is not helpful
        if let Some(group) = self.events[open].as_group()
            && group.group == VisitGroup::Sum
        {
            let mut commands = 0;
            let mut depth = 0usize;
            let removed = self
                .events
                .extract_if(open + 1.., |e| match e {
                    Event::Group(_) => {
                        depth += 1;
                        false
                    }
                    Event::Pop => {
                        depth -= 1;
                        false
                    }
                    Event::Put(Put::Command) if depth == 0 => {
                        commands += 1;
                        commands > 1
                    }
                    _ => false,
                })
                .count();
            if removed > 0 {
                self.events[open].as_group().unwrap().children -= removed;
            }
        }

        if let Some(parent) = self.group_start.last() {
            let [parent, child] = self
                .events
                .get_disjoint_mut([*parent, open])
                .unwrap()
                .map(|i| i.as_group().unwrap());

            let keep = match (parent.group, child.group) {
                _ if child.children == 0 => {
                    parent.children -= 1;
                    false
                }
                (_, VG::Global) => {
                    // Global is transparent - its children belong to the parent
                    parent.children += child.children - 1;
                    parent.optional |= child.optional;
                    false
                }
                (VG::Global, VG::Prod | VG::Sum | VG::Many) => {
                    // Global is transparent in usage: replace it with its child group
                    // so the child's grouping semantics are preserved. Flattening these
                    // groups would lose separators/alternation or violate the single-child
                    // invariant of a parent Many/Optional group.
                    let child = *child;
                    parent.group = child.group;
                    parent.children = child.children;
                    parent.visible = child.visible;
                    parent.optional = child.optional;
                    false
                }
                (VG::Global, _) => {
                    // parent is Global, child's items should propagate up
                    parent.children += child.children - 1;
                    parent.optional = child.optional;
                    false
                }
                (VG::Sum, VG::Optional) => {
                    // rule 1
                    parent.optional = true;
                    false
                }
                (VG::Prod, VG::Prod) | (VG::Sum, VG::Sum) => {
                    parent.children += child.children - 1;
                    parent.optional |= child.optional;
                    false
                }
                // Many keeps everything visible - each layer carries distinct
                // semantics that should be rendered independently.
                (VG::Many, VG::Many) => true, // nested repetitions: each renders its own `...`
                (VG::Many, VG::Optional) => true, // `.many()` internal `[xxx]...` pattern
                (VG::Many, VG::Prod | VG::Sum) => {
                    // When Many wraps Sum/Prod and Many itself carries the optional
                    // flag propagate it to the inner group
                    // so [(xxx)...] renders as [xxx]...
                    child.optional |= parent.optional;
                    // repeated group: `(xxx)...` or `[xxx]...`
                    // repeated alternatives: `(xxx | yyy)...`
                    true
                }
                (VG::Optional, VG::Many) => {
                    // `.optional().many()` - outer Optional later
                    //   collapses with Many's internal Optional
                    parent.optional = true;
                    true
                }
                (VG::Optional, VG::Optional) => {
                    // rule 7: collapsed nested optionals render as a single layer
                    // retain childn's optionality in parent
                    parent.optional |= child.optional;
                    false
                }
                // rule 6: Optional + Prod/Sum -> Prod/Sum renders `[...]` instead of `(...)`,
                (VG::Optional, VG::Prod | VG::Sum) => {
                    child.optional = true;
                    parent.optional = true; // suppress Optional's own bracket
                    true
                }
                // Prod keeps everything visible - each is a distinct element inside the product.
                (VG::Prod, VG::Many) => true, // repetition inside product: `(xxx)...`
                (VG::Prod, VG::Optional) => true, // optional item inside product: `[xxx]`
                // Keep Sum visible for genuine alternation; collapse when command
                // dedup has left only one alternative - no brackets needed.
                (VG::Prod, VG::Sum) => !child.collapsable_single(),
                // Sum keeps everything visible except Prod, whose brackets are redundant
                // inside the sum's alternation.
                (VG::Sum, VG::Many) => true, // repetition inside alternatives: `(xxx | yyy)...`
                (VG::Sum, VG::Prod) => {
                    child.visible = false; // hide Prod brackets, Sum already wraps in `(xxx | yyy)`
                    true
                }
            };

            if keep {
                self.events.push(Event::Pop)
            } else {
                self.events.remove(open);
            }
        } else {
            let g = self.events[open].as_group().unwrap();
            if g.collapsable_single() {
                self.events.remove(open);
            } else {
                self.events.push(Event::Pop);
            }
        }
    }
}

#[derive(Debug, Copy, Clone)]
enum ShortOrLong<'a> {
    Short(char),
    Long(&'a str),
}

impl<'a> ShortOrLong<'a> {
    fn from_short_long(summary: ShortLong<'a>) -> Option<Self> {
        match summary {
            ShortLong::Short(s) | ShortLong::Both(s, _) => Some(ShortOrLong::Short(s)),
            ShortLong::Long(l) => Some(ShortOrLong::Long(l)),
        }
    }

    fn from_named(named: &'a Named) -> Option<Self> {
        Self::from_short_long(ShortLong::from_names(&named.names)?)
    }

    fn from_lits(lits: &'a [crate::Lit<'static>]) -> Option<Self> {
        Self::from_short_long(ShortLong::from_lits(lits)?)
    }
}

#[derive(Debug, Clone)]
enum Put<'a> {
    Named {
        name: ShortOrLong<'a>,
        meta: Option<Metavar>,
    },
    Pos {
        meta: Metavar,
        strict: bool,
    },

    Command,
    Literal {
        name: ShortOrLong<'a>,
    },
    Text {
        text: Cow<'a, str>,
    },
}

#[derive(Debug, Copy, Clone)]
struct Group {
    group: VisitGroup,
    children: usize,
    visible: bool,
    /// Indicates that the group is optional rather than mandatory. Wraps contents in [xxx]
    optional: bool,
}

impl Group {
    /// A Sum/Prod with at most one visible child can be collapsed (its brackets are
    /// redundant) unless it carries the `optional` flag, in which case the brackets
    /// are semantically meaningful.
    fn collapsable_single(&self) -> bool {
        matches!(self.group, VisitGroup::Sum | VisitGroup::Prod)
            && self.children == 1
            && !self.optional
    }

    /// Returns the bracket pair to draw around this group, if any.
    ///
    /// - `Optional` group draws `[...]` unless absorbed by inner `Prod`/`Sum` (`optional` is set)
    /// - `Prod`/`Sum`, if `visible` draw either `(...)` or `[...]` depending on `optional`.
    ///   Some groups are hidden, for example when `Prod` is in a `Sum` - no need to draw
    ///   inner `Sum`.
    /// - `Many` and `Global` never produce brackets
    fn bracket_pair(&self) -> Option<(char, char)> {
        match self.group {
            VisitGroup::Optional if !self.optional => Some(('[', ']')),
            VisitGroup::Prod | VisitGroup::Sum if self.visible => Some(if self.optional {
                ('[', ']')
            } else {
                ('(', ')')
            }),
            _ => None,
        }
    }

    fn open_char(&self) -> Option<char> {
        self.bracket_pair().map(|(open, _)| open)
    }

    fn close_char(&self) -> Option<char> {
        self.bracket_pair().map(|(_, close)| close)
    }
}

#[derive(Debug, Clone)]
enum Event<'a> {
    Put(Put<'a>),
    Group(Group),
    Pop,
    BraceOpen,
    BraceClose,
}

impl Event<'_> {
    fn as_group(&mut self) -> Option<&mut Group> {
        match self {
            Event::Group(g) => Some(g),
            _ => None,
        }
    }
}

struct VisitNest<'i, 'a> {
    events: &'i mut Vec<Event<'a>>,
}

impl<'a> Visitor<'a> for VisitNest<'_, 'a> {
    fn option_parser(&mut self, _: &'a Info, _: &'a dyn Visited) {
        unreachable!();
    }

    fn item(&mut self, item: Item<'a>) {
        let event = match item {
            Item::Flag(FlagItem { named }) => {
                let Some(name) = ShortOrLong::from_named(named) else {
                    return;
                };
                Put::Named { name, meta: None }
            }
            Item::Arg(_) | Item::Positional(_) | Item::Nested(_) | Item::Section(_) => {
                unreachable!()
            }
            Item::Command(_) => Put::Command,
            Item::Literal(LiteralItem { names, .. }) => match ShortOrLong::from_lits(names) {
                Some(name) => Put::Literal { name },
                None => return,
            },
            Item::Rendered { text } => Put::Text { text },
        };
        self.events.push(Event::Put(event));
    }

    fn identify(&self) -> VKind {
        VKind::Usage
    }

    fn push_group(&mut self, _: VisitGroup) {}

    fn pop_group(&mut self) {}
}
