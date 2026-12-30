use crate::{
    Lit, Problem, Visited, Visitor,
    info::Info,
    traits::VKind,
    visitors::{ArgItem, CommandItem, FlagItem, LiteralItem, NestedItem},
};

use super::*;

/// Collects information about a single unexpected named argument and produces the
/// best matching problem, if any.
pub(crate) struct NamedErrorVisitor<'a> {
    checks: NameChecks<'a>,
    in_command: IsInCommand<'a>,
    scope: Scope,
}

struct NameChecks<'a> {
    once: IsAcceptedOnce<'a>,
    better: Option<BetterName<'a>>,
    ddash: Option<IsDDash>,
}

impl<'a> NameChecks<'a> {
    fn new(unexpected: &'a Name<'a>, value: Option<&(Adjacency, &OsStr)>) -> Self {
        let once = IsAcceptedOnce::new(unexpected);
        let better = match unexpected {
            Name::Short(_) => None,
            Name::Long(cow) => Some(BetterName::new(cow)),
        };
        let ddash = IsDDash::attempt(unexpected, value);
        Self {
            once,
            better,
            ddash,
        }
    }

    fn observe_named(&mut self, named: &'a Named) {
        self.once.observe_named(named);
        if let Some(better) = self.better.as_mut() {
            better.observe_named(named);
        }
        if let Some(ddash) = self.ddash.as_mut() {
            ddash.observe_named(named);
        }
    }

    fn problem(&self) -> Option<Problem> {
        self.once
            .problem()
            .or_else(|| self.better.as_ref().and_then(|v| v.problem()))
            .or_else(|| self.ddash.as_ref().and_then(|v| v.problem()))
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Scope {
    /// Regular named parsing: all checks are active and command/nested
    /// contexts are explored for [`IsInCommand`].
    Named,
    /// Traversal of a nested parser's outer trigger. All name checks are active
    /// and [`IsInCommand`] captures the trigger candidate from direct items.
    Trigger,
    /// Traversal of a nested outer trigger or its inner parser where only the
    /// item-collecting checks remain active.
    NamedOnly,
    /// Traversal inside a command or nested inner parser for [`IsInCommand`].
    Command,
}

impl<'a> NamedErrorVisitor<'a> {
    pub(crate) fn new(unexpected: &'a Name<'a>, value: Option<&(Adjacency, &OsStr)>) -> Self {
        Self {
            checks: NameChecks::new(unexpected, value),
            in_command: IsInCommand::new(unexpected),
            scope: Scope::Named,
        }
    }

    pub(crate) fn problem(&self) -> Option<Problem> {
        self.checks.problem().or_else(|| self.in_command.problem())
    }

    fn with_scope<T>(&mut self, scope: Scope, f: impl FnOnce(&mut Self) -> T) -> T {
        let prev = self.scope;
        self.scope = scope;
        let result = f(self);
        self.scope = prev;
        result
    }

    fn observe_named(&mut self, named: &'a Named) {
        self.checks.observe_named(named);
        self.in_command.observe_named(named);
    }

    fn item_named(&mut self, item: Item<'a>) {
        match item {
            Item::Flag(FlagItem { named }) | Item::Arg(ArgItem { named, .. }) => {
                self.observe_named(named);
            }
            Item::Nested(NestedItem { outer, inner }) => {
                if self.in_command.candidate.is_some() {
                    self.with_scope(Scope::NamedOnly, |v| outer.visit(v));
                } else {
                    self.in_command.trigger = None;
                    self.with_scope(Scope::Trigger, |v| outer.visit(v));

                    if let Some(trigger) = self.in_command.trigger.take() {
                        self.in_command.current_ctx = Some(trigger);
                        self.with_scope(Scope::Command, |v| inner.visit(v));
                        self.in_command.current_ctx = None;
                    }
                }
            }
            Item::Command(CommandItem { names, inner, .. }) => {
                if self.in_command.candidate.is_none() && self.in_command.current_ctx.is_none() {
                    self.in_command.current_ctx = names.first().map(Candidate::Command);
                    self.with_scope(Scope::Command, |v| inner.visit(v));
                    self.in_command.current_ctx = None;
                }
            }
            Item::Positional(_) | Item::Literal(_) | Item::Section(_) | Item::Rendered { .. } => {}
        }
    }

    fn item_trigger(&mut self, item: Item<'a>) {
        match item {
            Item::Flag(FlagItem { named }) => {
                self.checks.observe_named(named);
                self.in_command.trigger = named.names.first().map(Candidate::NamedFlag);
            }
            Item::Arg(ArgItem { named, .. }) => {
                self.checks.observe_named(named);
            }
            Item::Command(CommandItem { names, .. }) | Item::Literal(LiteralItem { names, .. }) => {
                self.in_command.trigger = names.first().map(Candidate::Keyword);
            }
            Item::Nested(NestedItem { outer, .. }) => {
                self.with_scope(Scope::NamedOnly, |v| outer.visit(v));
            }
            Item::Positional(_) | Item::Section(_) | Item::Rendered { .. } => {}
        }
    }

    fn item_named_only(&mut self, item: Item<'a>) {
        match item {
            Item::Flag(FlagItem { named }) | Item::Arg(ArgItem { named, .. }) => {
                self.checks.observe_named(named);
            }
            Item::Nested(NestedItem { outer, .. }) => outer.visit(self),
            Item::Literal(_)
            | Item::Command(_)
            | Item::Positional(_)
            | Item::Section(_)
            | Item::Rendered { .. } => {}
        }
    }

    fn item_command(&mut self, item: Item<'a>) {
        if self.in_command.candidate.is_some() {
            return;
        }
        match item {
            Item::Flag(FlagItem { named }) | Item::Arg(ArgItem { named, .. }) => {
                self.in_command.observe_named(named);
            }
            Item::Nested(NestedItem { inner, .. }) => inner.visit(self),
            Item::Positional(_)
            | Item::Command(_)
            | Item::Literal(_)
            | Item::Section(_)
            | Item::Rendered { .. } => {}
        }
    }
}

impl<'a> Visitor<'a> for NamedErrorVisitor<'a> {
    fn option_parser(&mut self, _: &'a Info, inner: &'a dyn Visited) {
        match self.scope {
            Scope::Named | Scope::NamedOnly => inner.visit(self),
            Scope::Trigger => self.with_scope(Scope::NamedOnly, |v| inner.visit(v)),
            Scope::Command if self.in_command.candidate.is_none() => inner.visit(self),
            Scope::Command => {}
        }
    }

    fn item(&mut self, item: Item<'a>) {
        match self.scope {
            Scope::Named => self.item_named(item),
            Scope::Trigger => self.item_trigger(item),
            Scope::NamedOnly => self.item_named_only(item),
            Scope::Command => self.item_command(item),
        }
    }

    fn push_group(&mut self, group: VisitGroup) {
        if self.scope != Scope::Command {
            self.checks.once.push_group(group);
        }
    }

    fn pop_group(&mut self) {
        if self.scope != Scope::Command {
            self.checks.once.pop_group();
        }
    }

    fn identify(&self) -> VKind {
        VKind::Error
    }
}

/// Collects information about a single unexpected positional argument and produces
/// the best matching problem, if any.
pub(crate) struct PositionalErrorVisitor<'a> {
    valid: ValidLiteral<'a>,
}

impl<'a> PositionalErrorVisitor<'a> {
    pub(crate) fn new(target: &'a str) -> Self {
        Self {
            valid: ValidLiteral::new(target),
        }
    }

    pub(crate) fn problem(&self) -> Option<Problem> {
        self.valid.problem()
    }
}

impl<'a> Visitor<'a> for PositionalErrorVisitor<'a> {
    fn option_parser(&mut self, _: &'a Info, inner: &'a dyn Visited) {
        inner.visit(self);
    }

    fn item(&mut self, item: Item<'a>) {
        if let Item::Command(CommandItem { names, .. }) | Item::Literal(LiteralItem { names, .. }) =
            item
        {
            self.valid.observe_names(names);
        }
    }

    fn push_group(&mut self, _: VisitGroup) {}

    fn pop_group(&mut self) {}

    fn identify(&self) -> VKind {
        VKind::Error
    }
}

/// Check if parser accepts a certain named item only once
#[derive(Debug)]
struct IsAcceptedOnce<'a> {
    name: &'a Name<'a>,
    known: KnownName,
    stack: Vec<VisitGroup>,
    in_many: usize,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
enum KnownName {
    No,
    Single,
    Many,
}

impl<'a> IsAcceptedOnce<'a> {
    fn new(name: &'a Name<'a>) -> Self {
        Self {
            name,
            known: KnownName::No,
            stack: Vec::new(),
            in_many: 0,
        }
    }

    fn observe_named(&mut self, named: &'a Named) {
        if named.names.contains(self.name) {
            let known = if self.in_many > 0 {
                KnownName::Many
            } else {
                KnownName::Single
            };
            self.known = self.known.max(known);
        }
    }

    fn push_group(&mut self, group: VisitGroup) {
        self.stack.push(group);
        if group == VisitGroup::Many {
            self.in_many += 1;
        }
    }

    fn pop_group(&mut self) {
        let group = self.stack.pop().expect("unbalanced visit groups");
        if group == VisitGroup::Many {
            self.in_many -= 1;
        }
    }

    fn problem(&self) -> Option<Problem> {
        match self.known {
            KnownName::No | KnownName::Many => None,
            KnownName::Single => Some(Problem::OnlyOnce {
                name: self.name.clone().into_owned(),
            }),
        }
    }
}

struct BestMatch<'a> {
    target: &'a str,
    best: &'a str,
    distance: f32,
    prefix_len: usize,
}

impl<'a> BestMatch<'a> {
    const MAX_DISTANCE: f32 = 0.4;

    fn new(target: &'a str, prefix_len: usize) -> Self {
        Self {
            target,
            best: "",
            distance: f32::INFINITY,
            prefix_len,
        }
    }

    fn observe(&mut self, candidate: &'a str) {
        let max_len = self.target.len().max(candidate.len());

        // skip long inputs - users ain't typing 100+ chars.
        // distance is at least length difference, estimate best possible and skip if too big
        let denom = max_len + self.prefix_len;
        if max_len > 100
            || (self.target.len().abs_diff(candidate.len()) as f32 / (denom as f32) + 1e-50)
                > Self::MAX_DISTANCE.min(self.distance)
        {
            return;
        }
        let distance = damerau_levenshtein(self.target, candidate, self.prefix_len);
        if distance < self.distance {
            self.distance = distance;
            self.best = candidate;
        }
    }

    fn best(&self) -> Option<&'a str> {
        (self.distance <= Self::MAX_DISTANCE).then_some(self.best)
    }
}

struct BetterName<'a> {
    matcher: BestMatch<'a>,
}

impl<'a> BetterName<'a> {
    fn new(target: &'a str) -> Self {
        Self {
            matcher: BestMatch::new(target, 2),
        }
    }

    fn observe_named(&mut self, named: &'a Named) {
        for name in &named.names {
            if let Name::Long(long_possible) = name {
                self.matcher.observe(long_possible);
            }
        }
    }

    fn problem(&self) -> Option<Problem> {
        let best = self.matcher.best()?;
        Some(Problem::DidYouName {
            target: Name::Long(Cow::Owned(self.matcher.target.to_owned())),
            best: Name::Long(Cow::Owned(best.to_owned())),
        })
    }
}

struct ValidLiteral<'a> {
    matcher: BestMatch<'a>,
}

impl<'a> ValidLiteral<'a> {
    fn new(target: &'a str) -> Self {
        Self {
            matcher: BestMatch::new(target, 0),
        }
    }

    fn observe_names(&mut self, names: &'a [Lit<'static>]) {
        for name in names {
            if let Name::Long(name) = &name.0 {
                self.matcher.observe(name);
            }
        }
    }

    fn problem(&self) -> Option<Problem> {
        let best = self.matcher.best()?;
        Some(Problem::DidYouMeanLit {
            target: self.matcher.target.to_owned(),
            best: best.to_owned(),
        })
    }
}

struct IsDDash {
    name: String,
    exists: bool,
}

impl IsDDash {
    fn attempt(unexpected: &Name<'_>, value: Option<&(Adjacency, &OsStr)>) -> Option<Self> {
        let (adj, value) = value?;
        let (Name::Short(prefix), Adjacency::Immediate) = (unexpected, adj) else {
            return None;
        };
        let suffix = value.to_str()?;
        let mut name = String::with_capacity(suffix.len() + 4);
        name.push(*prefix);
        name.push_str(suffix);

        Some(Self {
            name,
            exists: false,
        })
    }

    fn observe_named(&mut self, named: &Named) {
        if !self.exists {
            self.exists = named
                .names
                .iter()
                .any(|name| matches!(name, Name::Long(actual) if actual == &self.name));
        }
    }

    fn problem(&self) -> Option<Problem> {
        self.exists.then(|| Problem::TryDDash {
            name: self.name.clone(),
        })
    }
}

/// Given a named item, check if there's a command or nested parser at the
/// current level that accepts it, and remember the name.
struct IsInCommand<'a> {
    /// name we are looking for
    target: &'a Name<'a>,
    /// A candidate, if we found it
    candidate: Option<Candidate<'a>>,
    /// Context currently being explored
    current_ctx: Option<Candidate<'a>>,
    /// Candidate collected while traversing a nested parser's outer trigger
    trigger: Option<Candidate<'a>>,
}

#[derive(Clone, Copy)]
enum Candidate<'a> {
    Command(&'a Lit<'static>),
    NamedFlag(&'a Name<'static>),
    Keyword(&'a Lit<'static>),
}

impl<'a> Candidate<'a> {
    fn into_problem(self, name: Name<'static>) -> Problem {
        match self {
            Candidate::Command(cmd) => Problem::TryInCommand {
                cmd: cmd.clone(),
                name,
            },
            Candidate::NamedFlag(n) => Problem::TryInNested {
                outer: n.to_string(),
                name,
            },
            Candidate::Keyword(l) => Problem::TryInNested {
                outer: l.to_string(),
                name,
            },
        }
    }
}

impl<'a> IsInCommand<'a> {
    fn new(target: &'a Name<'a>) -> Self {
        Self {
            target,
            candidate: None,
            current_ctx: None,
            trigger: None,
        }
    }

    fn observe_named(&mut self, named: &'a Named) {
        if self.candidate.is_some() || !named.names.contains(self.target) {
            return;
        }
        if let Some(ctx) = self.current_ctx {
            self.candidate = Some(ctx);
        }
    }

    fn problem(&self) -> Option<Problem> {
        let candidate = self.candidate?;
        Some(candidate.into_problem(self.target.clone().into_owned()))
    }
}
