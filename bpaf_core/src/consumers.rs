use std::{marker::PhantomData, str::FromStr};

use crate::{
    complete::{Completer, complete_value},
    error::MissingItem,
    macros::{derive_ref, example_cd},
    os_str::parse_os_str,
    visitors::{ArgItem, FlagItem, LiteralItem, NestedItem, PositionalItem, ShortLong},
};

use super::*;

/// Marker: an environment variable was attached to a parser
#[derive(Debug, Clone)]
pub enum HasEnv {}

/// Marker: no environment variable is attached to a parser
#[derive(Debug, Clone)]
pub enum NoEnv {}

/// Precursor for named parsers - flags, switches, etc
///
/// Create with [`short`], [`long`] or [`env()`]
///
#[doc = example_cd!("named")]
#[derive(Debug, Clone)]
pub struct Named<K = NoEnv> {
    pub(crate) names: Vec<Name<'static>>,
    pub(crate) env: Vec<&'static str>,
    pub(crate) help: Option<&'static str>,
    /// Marker that prevents `.nest()` on a trigger with env vars
    has_env: PhantomData<fn() -> K>,
}

impl<K> Named<K> {
    pub(crate) fn get_short_and_long(&self) -> (Option<char>, Option<&Cow<'static, str>>) {
        let mut short = None;
        let mut long = None;
        for name in &self.names {
            match name {
                Name::Short(s) => short = short.or(Some(*s)),
                Name::Long(l) => long = long.or(Some(l)),
            }
        }
        (short, long)
    }

    /// Iterate names with long names first
    pub(crate) fn all_names_long_first(&self) -> impl Iterator<Item = &Name<'static>> {
        self.names
            .iter()
            .filter(|n| matches!(n, Name::Long(_)))
            .chain(self.names.iter().filter(|n| matches!(n, Name::Short(_))))
    }

    /// Get [`Name`] with a preference to long
    pub(crate) fn name_long_or_short(&self) -> Option<Name<'static>> {
        match ShortLong::from_names(&self.names)? {
            ShortLong::Short(s) => Some(Name::Short(s)),
            ShortLong::Long(l) | ShortLong::Both(_, l) => {
                Some(Name::Long(Cow::Owned(l.to_owned())))
            }
        }
    }

    fn get_env(&self) -> Option<OsString> {
        self.env.iter().find_map(std::env::var_os)
    }

    pub(crate) fn missing_item(&self, meta: Option<Metavar>) -> MissingItem {
        if let Some(name) = self.name_long_or_short() {
            MissingItem::Named { name, meta }
        } else if let Some(var_name) = self.env.first() {
            MissingItem::EnvVar { var_name }
        } else {
            unreachable!("Named starts either with name or an env var")
        }
    }
}

/// A builder for a flag or an option-argument that starts with a short name (`-v`)
#[doc = example_cd!("named")]
#[doc = derive_ref!("short")]
pub fn short(name: char) -> Named<NoEnv> {
    Named {
        names: vec![Name::Short(name)],
        env: Vec::new(),
        help: None,
        has_env: PhantomData,
    }
}

/// A builder for a flag or an option-argument that starts with a long name (`--flag`)
#[doc = example_cd!("named")]
#[doc = derive_ref!("long")]
pub fn long<N>(name: N) -> Named<NoEnv>
where
    N: Into<Cow<'static, str>>,
{
    Named {
        names: vec![Name::Long(name.into())],
        env: Vec::new(),
        help: None,
        has_env: PhantomData,
    }
}

/// A builder for a flag or an option-argument that reads an environment variable
///
/// Unlike a parser created with [`short`] or [`long`], the result can't be used as
/// a [`Named::nest`] trigger.
#[doc = example_cd!("named")]
#[doc = derive_ref!("env")]
pub fn env(name: &'static str) -> Named<HasEnv> {
    Named {
        names: Vec::new(),
        env: vec![name],
        help: None,
        has_env: PhantomData,
    }
}

impl<K> Named<K> {
    /// Add a short name (`-f`) to a flag or an option-argument
    #[doc = example_cd!("named")]
    #[doc = derive_ref!("short")]
    pub fn short(mut self, name: char) -> Self {
        self.names.push(Name::Short(name));
        self
    }

    /// Add a long name (`--flag`) to a flag or an option-argument
    #[doc = example_cd!("named")]
    #[doc = derive_ref!("long")]
    pub fn long(mut self, name: impl Into<Cow<'static, str>>) -> Self {
        self.names.push(Name::Long(name.into()));
        self
    }

    /// Add an environment variable check to a flag or an option-argument
    ///
    /// The parser can't be used as a [`Named::nest`] trigger later, see
    /// [`env()`] for details.
    #[doc = example_cd!("named")]
    #[doc = derive_ref!("env")]
    pub fn env(mut self, name: &'static str) -> Named<HasEnv> {
        self.env.push(name);
        self.recast()
    }

    /// Rebuild the parser with a different state marker, keeping everything else as is
    fn recast<K2>(self) -> Named<K2> {
        Named {
            names: self.names,
            env: self.env,
            help: self.help,
            has_env: PhantomData,
        }
    }

    /// Add a help message for this flag or option-argument
    ///
    /// `bpaf` displays the message in the `--help` output. See the
    /// [help](crate::api::help) module for the formatting rules.
    ///
    #[doc = example_cd!("named")]
    #[doc = derive_ref!("help")]
    pub fn help(mut self, help: &'static str) -> Self {
        self.help = Some(help);
        self
    }

    /// Create a boolean flag that is `true` when the named item is present
    ///
    #[doc = example_cd!("switch")]
    #[doc = derive_ref!("switch")]
    pub fn switch(self) -> Flag<bool> {
        Flag {
            present: true,
            absent: Some(false),
            named: self.recast(),
        }
    }
    /// Map the presence or absence of a named item to one of two values
    ///
    #[doc = example_cd!("flag")]
    #[doc = derive_ref!("flag")]
    pub fn flag<T>(self, present: T, absent: T) -> Flag<T> {
        Flag {
            present,
            absent: Some(absent),
            named: self.recast(),
        }
    }

    /// Create a flag with no absent value
    ///
    #[doc = example_cd!("req_flag")]
    #[doc = derive_ref!("req_flag")]
    pub fn req_flag<T>(self, present: T) -> Flag<T> {
        Flag {
            present,
            absent: None,
            named: self.recast(),
        }
    }

    /// Parse an option-argument from a named item
    ///
    /// The parser accepts a value as a separate item (`--name VALUE`), attached
    /// with `=` (`--name=VALUE`) or, for a short name, directly adjacent to the
    /// name (`-nVALUE`). The value is parsed using the target type's [`FromStr`]
    /// instance. When the named item is missing from the command line, the parser
    /// tries the environment variables added with [`Named::env`].
    ///
    #[doc = example_cd!("argument")]
    #[doc = derive_ref!("argument")]
    pub fn argument<T>(self, metavar: &'static str) -> Argument<BasicArgument<T>> {
        Argument(BasicArgument {
            named: self.recast(),
            metavar: Metavar(metavar),
            ctx: PhantomData,
            adjacent: false,
        })
    }
}

/// Marker trait for the parsers that can be used as a [`Named::nest`] trigger
///
/// Implemented for [`NoEnv`] only. An environment variable matches at any position,
/// so a parser that contains the env can't be used for any `nest` trigger.
///
/// This is an implementation detail just to have `diagnostic::on_unimplemented`.
/// Pay no attention to the man behind the curtain.
#[diagnostic::on_unimplemented(
    message = "`env(...)` parsers cannot be used with `nest`",
    note = "`nest` needs a fixed trigger position, give the parser a name with \
            just `short(...)` or `long(...)` instead"
)]
pub trait NestTrigger {}

impl NestTrigger for NoEnv {}

impl<K> Named<K> {
    /// Consume the named item and run an inner parser on the following items
    ///
    /// The trigger must not have any environment variable attached ([`env()`], [`Named::env`]).
    #[doc = example_cd!("nest")]
    pub fn nest<T: 'static, P: Parser<Output = T> + 'static>(self, inner: P) -> Nested<T>
    where
        K: NestTrigger,
    {
        Nested {
            outer: self.req_flag(()).into_box(),
            inner: inner.into_box(),
        }
    }
}

/// A combination of two parsers - right after seeing `A` parse `B`
///
/// Deals with things like multi argument options or inline commands.
///
/// Start by creating the inner parser and a [`Named`] or [`Literal`] parser
/// for the trigger then call [`Named::nest`] or [`Literal::nest`]
pub struct Nested<T> {
    outer: BoxParser<()>,
    inner: BoxParser<T>,
}

impl<T: 'static> Parser for Nested<T> {
    type Output = T;
    async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<T, Error> {
        self.outer.eval(ctx.clone()).await?;
        let inner = ctx.fork(None, &self.inner);
        let scope_start = inner.shared.next_free.get();
        // cursor is now shared; save, advance past trigger, run inner, then restore
        let saved = ctx.cursor().get();
        ctx.cursor().set(saved + 1);

        let r = inner.run_inner_executor(true, &self.inner, None, scope_start);

        let end = ctx.cursor().get();
        let consumed = end - saved - 1;

        if let Err(e) = &r {
            let msg = match e {
                crate::Error::Problem(_, problem) => Some(problem.to_string()),
                crate::Error::Missing(m) => Some(m.to_string()),
                _ => None,
            };
            if let Some(msg) = msg {
                let cur = ctx.shared.current_task.borrow();
                ctx.shared
                    .conflicts
                    .borrow_mut()
                    .push(crate::Conflict::Caught {
                        pos: saved,
                        msg,
                        id: cur.id,
                        global: cur.global,
                    });
            }
        }

        ctx.consume(consumed);
        ctx.cursor().set(saved);

        match r {
            // the trigger value was there so we can't simply handle
            // missing value with `.fallback()` or similar
            Err(crate::Error::Missing(m)) => Err(crate::Error::Problem(
                saved,
                Problem::Dynamic { err: m.to_string() },
            )),
            other => other,
        }
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        visitor.item(Item::Nested(NestedItem {
            outer: &self.outer,
            inner: &self.inner,
        }));
    }
}

impl<T> Leaf for Nested<T> {}

/// Parser for a literal value such as `build`
///
/// Create from [`Literal::flag`], [`Literal::req_flag`], [`Literal::switch`]. Similar
/// to command parser but doesn't create a sub-parser with separate help
pub struct Keyword<T> {
    pub(crate) present: T,
    pub(crate) absent: Option<T>,
    pub(crate) named: Literal,
}

impl<T> Keyword<T> {
    /// Add a help message for this literal parser
    ///
    /// `bpaf` displays the message in the `--help` output.
    ///
    #[doc = example_cd!("literal")]
    #[doc = derive_ref!("help")]
    pub fn help(mut self, help: &'static str) -> Self {
        self.named.help = Some(help);
        self
    }
}

/// Precursor for named literal parsers - flags, switches, etc
///
/// Create with [`literal`]
///
/// Unlike [`Named`], parsers generated with `Literal` match named
/// items without leading `--`: `litral("verbose")` will match user
/// pass a literal `verbose`.
///
#[doc = example_cd!("literal")]
pub struct Literal<K = NoEnv> {
    pub(crate) help: Option<&'static str>,
    pub(crate) names: Vec<Lit<'static>>,
    pub(crate) env: Vec<&'static str>,
    pub(crate) has_env: PhantomData<fn() -> K>,
}

/// A builder for a literal flag with a long name (`verbose`)
///
#[doc = example_cd!("literal")]
pub fn literal<N: Into<Cow<'static, str>>>(name: N) -> Literal {
    Literal {
        names: vec![Lit(Name::Long(name.into()))],
        help: None,
        env: Vec::new(),
        has_env: PhantomData,
    }
}

/// # Configuration methods
///
/// Configure matching names and help for literal parsers
impl<K> Literal<K> {
    /// Add a short name (`a`) to a literal matcher
    ///
    #[doc = example_cd!("literal")]
    pub fn short(mut self, name: char) -> Self {
        self.names.push(Lit(Name::Short(name)));
        self
    }

    /// Add a long name (`alpha`) to a literal matcher
    ///
    #[doc = example_cd!("literal")]
    pub fn long<N: Into<Cow<'static, str>>>(mut self, name: N) -> Self {
        self.names.push(Lit(Name::Long(name.into())));
        self
    }

    /// Add an environment variable check to this literal parser
    ///
    /// For flags the literal is treated as present when the variable is set,
    /// for [`Literal::argument`] the variable supplies the value.
    pub fn env(mut self, name: &'static str) -> Literal<HasEnv> {
        self.env.push(name);
        self.recast()
    }

    /// Rebuild the parser with a different state marker, keeping everything else as is
    fn recast<K2>(self) -> Literal<K2> {
        Literal {
            names: self.names,
            env: self.env,
            help: self.help,
            has_env: PhantomData,
        }
    }

    fn get_env(&self) -> Option<OsString> {
        self.env.iter().find_map(std::env::var_os)
    }

    /// Add a help message for this literal parser
    ///
    /// `bpaf` displays the message in the `--help` output. Use [`Keyword::help`]
    /// to attach a help message after finalization instead.
    ///
    #[doc = example_cd!("literal")]
    #[doc = derive_ref!("help")]
    pub fn help(mut self, help: &'static str) -> Self {
        self.help = Some(help);
        self
    }
}

/// # Parser finalization methods
///
/// Consume the builder and turn it into a command line [`Parser`]
impl<K> Literal<K> {
    /// Create a boolean flag that is `true` when the literal is present
    ///
    /// Equivalent to [`Self::flag`] with `true` and `false` as values.
    ///
    #[doc = example_cd!("literal_flag")]
    pub fn switch(self) -> Keyword<bool> {
        Keyword {
            named: self.recast(),
            present: true,
            absent: Some(false),
        }
    }

    /// Create a flag with no absent value
    ///
    /// The parser succeeds only when the literal is present on the command line.
    ///
    #[doc = example_cd!("literal_req_flag")]
    pub fn req_flag<T: 'static>(self, value: T) -> Keyword<T> {
        Keyword {
            named: self.recast(),
            present: value,
            absent: None,
        }
    }

    /// Map the presence or absence of the literal to one of two values
    ///
    #[doc = example_cd!("literal_flag")]
    pub fn flag<T: 'static>(self, present: T, absent: T) -> Keyword<T> {
        Keyword {
            named: self.recast(),
            present,
            absent: Some(absent),
        }
    }

    /// Parse an argument that follows this literal
    ///
    /// The parser accepts the literal followed by a value parsed with
    /// [`FromStr`]. When the literal is missing from the command line, the
    /// value is read from the environment variables added with [`Self::env`].
    pub fn argument<T: 'static>(self, metavar: &'static str) -> LiteralArgument<T> {
        LiteralArgument {
            trigger: self.req_flag(()),
            value: positional(metavar),
        }
    }
}

impl<K> Literal<K> {
    /// Consume the literal and run an inner parser on the following items
    ///
    /// The literal is required, the inner parser only sees items after it.
    /// This creates a [`Nested`] parser.
    ///
    #[doc = example_cd!("literal_nest")]
    pub fn nest<T: 'static, P: Parser<Output = T> + 'static>(self, inner: P) -> Nested<T>
    where
        K: NestTrigger,
    {
        Nested {
            outer: self.req_flag(()).into_box(),
            inner: inner.into_box(),
        }
    }
}

impl Visited for () {
    fn visit<'a>(&'a self, _: &mut dyn Visitor<'a>) {}
}
impl<T: Clone + 'static> Parser for Keyword<T> {
    type Output = T;
    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        let item = Item::Literal(LiteralItem {
            names: &self.named.names,
            help: self.named.help,
            env: &self.named.env,
        });
        if self.absent.is_some() {
            visitor.push_group(VisitGroup::Optional);
            visitor.item(item);
            visitor.pop_group();
        } else {
            visitor.item(item);
        }
    }
    async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<T, Error> {
        let present = ctx.parse_literal(&self.named).await?;
        let value = if present || self.named.get_env().is_some() {
            &self.present
        } else if let Some(absent) = &self.absent {
            absent
        } else {
            return Err(Error::missing(MissingItem::Lit {
                value: self.named.names[0].clone(),
            }));
        };
        Ok(value.clone())
    }
}

impl<T> Leaf for Keyword<T> {}

/// Parser for a literal followed by an argument
///
/// Create it with [`Literal::argument`]
pub struct LiteralArgument<T> {
    trigger: Keyword<()>,
    value: Positional<T>,
}

impl<T> LiteralArgument<T> {
    /// Add a help message for this literal argument
    pub fn help(mut self, help: &'static str) -> Self {
        self.trigger = self.trigger.help(help);
        self
    }
}

impl<T> Parser for LiteralArgument<T>
where
    T: FromStr + 'static,
    <T as FromStr>::Err: std::fmt::Display,
{
    type Output = T;

    async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<T, Error> {
        let saved = ctx.cursor().get();
        let found = ctx.parse_literal(&self.trigger.named).await?;
        if found {
            let inner = ctx.fork(None, &self.value);
            let scope_start = inner.shared.next_free.get();
            ctx.cursor().set(saved + 1);
            let res = inner.run_inner_executor(true, &self.value, None, scope_start);
            let end = ctx.cursor().get();
            ctx.consume(end - saved - 1);
            ctx.cursor().set(saved);
            match res {
                // the literal was present, so a missing value can't be caught
                Err(Error::Missing(m)) => Err(Error::Problem(
                    saved,
                    Problem::Dynamic { err: m.to_string() },
                )),
                other => other,
            }
        } else if let Some(os) = self.trigger.named.get_env() {
            parse_os_str(&os).map_err(|p| Error::Problem(u32::MAX, p))
        } else {
            Err(Error::missing(MissingItem::Lit {
                value: self.trigger.named.names[0].clone(),
            }))
        }
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        visitor.item(Item::Nested(NestedItem {
            outer: &self.trigger,
            inner: &self.value,
        }));
    }
}

impl<T> Leaf for LiteralArgument<T> {}

/// Named flag - maps the presence or absence of a named item to one of two values
///
/// Create it with [`Named::flag`], [`Named::req_flag`] or [`Named::switch`]
pub struct Flag<T> {
    present: T,
    absent: Option<T>,
    pub(crate) named: Named,
}

impl<T: Clone + 'static> Parser for Flag<T> {
    type Output = T;
    async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<T, Error> {
        let res = ctx.parse_flag(&self.named).await?;
        if res || self.named.get_env().is_some() {
            Ok(self.present.clone())
        } else if let Some(absent) = &self.absent {
            Ok(absent.clone())
        } else {
            Err(Error::missing(self.named.missing_item(None)))
        }
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        let item = Item::Flag(FlagItem { named: &self.named });
        if self.absent.is_some() {
            visitor.push_group(VisitGroup::Optional);
            visitor.item(item);
            visitor.pop_group();
        } else {
            visitor.item(item);
        }
    }
}
impl<T> Leaf for Flag<T> {}

impl<T> Flag<T> {
    /// Add a help message for this flag to display in the `--help` output
    ///
    #[doc = example_cd!("flag")]
    #[doc = derive_ref!("help")]
    pub fn help(mut self, help: &'static str) -> Self {
        self.named.help = Some(help);
        self
    }
}

impl<T: Clone> Flag<T> {
    /// Make the flag succeed with the present value when the named item is absent
    ///
    /// Use it on one of the [`Named::req_flag`] alternatives.
    ///
    #[doc = example_cd!("flag")]
    /// Change this flag to be the default one when used to select between a group of flags
    #[doc = derive_ref!("default")]
    pub fn default(mut self) -> Self {
        self.absent = Some(self.present.clone());
        self
    }
}

/// Named argument. Parse `VALUE` in `--name VALUE` using [`FromStr`]
///
/// Create it with [`Named::argument`]
pub struct Argument<I>(I);

impl<I: ArgumentLike> Argument<I> {
    /// Require the value to be attached to the name with `=`
    ///
    /// Without this modifier `bpaf` also accepts a value that follows the name
    /// as a separate item.
    ///
    #[doc = example_cd!("argument_modifiers")]
    #[doc = derive_ref!("adjacent")]
    pub fn adjacent(self) -> Self {
        Argument(self.0.adjacent())
    }

    /// Accept values that start with `-`
    ///
    /// Without this modifier `bpaf` treats such items as names and reports a
    /// missing value. This method requires the target type to implement
    /// [`FromStr`].
    ///
    #[doc = example_cd!("argument_modifiers")]
    #[doc = derive_ref!("negative_lit")]
    pub fn negative_lit(self) -> Argument<NegArgument<I>>
    where
        I::Output: FromStr + 'static,
        <I::Output as std::str::FromStr>::Err: std::fmt::Display,
    {
        Argument(self.0.negative_lit())
    }

    /// Run a handler when the name is present but the value is missing
    ///
    /// The handler returns a value or a custom error message.
    ///
    #[doc = example_cd!("argument_modifiers")]
    #[doc = derive_ref!("on_missing_value")]
    pub fn on_missing_value<F: Fn() -> Result<I::Output, String>>(
        self,
        handler: F,
    ) -> Argument<OnMissingValue<I, F>> {
        Argument(self.0.on_missing_value(handler))
    }
}

impl<P: Parser> Argument<P> {
    /// Add a shell completion function for the values produced by this parser
    ///
    #[doc = example_cd!("complete")]
    #[doc = derive_ref!("complete")]
    pub fn complete<C, F: Completer<C>>(self, c: F) -> WithComplete<Argument<P>, F, C> {
        WithComplete {
            inner: self,
            ctr: c,
            ctx: PhantomData,
        }
    }
}

impl<P: Parser> Parser for Argument<P> {
    type Output = P::Output;

    async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<P::Output, Error> {
        self.0.eval(ctx).await
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        self.0.visit(visitor)
    }
}

impl<P> Leaf for Argument<P> {}

/// Internal `Parser` for a named argument that parses the value using [`FromStr`]
///
/// Create it wrapped in an [`Argument`] with [`Named::argument`]
pub struct BasicArgument<T> {
    named: Named,
    metavar: Metavar,
    ctx: PhantomData<T>,
    adjacent: bool,
}

/// Parser for a named argument with a custom missing value handler
///
/// Created with [`Argument::on_missing_value`]
pub struct OnMissingValue<P, F> {
    arg: P,
    handler: F,
}

impl<P, F> Parser for OnMissingValue<P, F>
where
    P: Parser,
    F: Fn() -> Result<P::Output, String>,
{
    type Output = P::Output;

    async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<Self::Output, Error> {
        let r = self.arg.eval(ctx.clone()).await;
        let Err(Error::Problem(
            i,
            Problem::WrongArgument {
                meta: _,
                name: _,
                value: None,
            },
        )) = r
        else {
            return r;
        };
        match (self.handler)() {
            Ok(v) => {
                ctx.consume(1);
                Ok(v)
            }
            Err(err) => Err(Error::Problem(i, Problem::Dynamic { err })),
        }
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        self.arg.visit(visitor)
    }
}

impl<T> Parser for BasicArgument<T>
where
    T: FromStr + 'static,
    <T as std::str::FromStr>::Err: std::fmt::Display,
{
    type Output = T;
    async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<T, Error> {
        let res = ctx.parse_arg(&self.named, self.metavar).await?;
        if let Some(os) = res {
            if self.adjacent && ctx.shared.current_task.borrow().consumed == 2 {
                let cursor = ctx.cursor().get();
                let name = ctx.shared.args[cursor].to_string_lossy().into_owned();
                let value = ctx.shared.args[cursor + 1].to_string_lossy().into_owned();
                let problem = Problem::NotAdjacent { name, value };
                Err(Error::Problem(cursor, problem))
            } else {
                parse_os_str(os).map_err(|e| problem_at_pos(&ctx, e))
            }
        } else if let Some(os) = self.named.get_env() {
            parse_os_str(&os).map_err(|p| Error::Problem(u32::MAX, p))
        } else {
            Err(Error::missing(self.named.missing_item(Some(self.metavar))))
        }
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        let item = Item::Arg(ArgItem {
            named: &self.named,
            meta: self.metavar,
        });
        visitor.item(item);
    }
}

/// Parser for a named argument that accepts values starting with `-`
///
/// Created with [`Argument::negative_lit`]
pub struct NegArgument<P> {
    inner: P,
}

impl<P> Parser for NegArgument<P>
where
    P: Parser,
    P::Output: FromStr + 'static,
    <P::Output as std::str::FromStr>::Err: std::fmt::Display,
{
    type Output = P::Output;
    async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<P::Output, Error> {
        let r = self.inner.eval(ctx.clone()).await;
        let Err(Error::Problem(
            _,
            Problem::WrongArgument {
                meta: _,
                name: _,
                value: Some(value),
            },
        )) = &r
        else {
            return r;
        };

        match value.parse::<P::Output>() {
            Ok(v) => {
                ctx.consume(2);
                Ok(v)
            }
            Err(_) => r,
        }
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        self.inner.visit(visitor)
    }
}

impl<T> Argument<BasicArgument<T>> {
    /// Add a help message for this argument to display in the `--help` output
    ///
    #[doc = example_cd!("argument")]
    #[doc = derive_ref!("help")]
    pub fn help(mut self, help: &'static str) -> Self {
        self.0.named.help = Some(help);
        self
    }
}

impl<T: 'static> Positional<T> {
    /// Add a shell completion function for the values produced by this parser
    ///
    #[doc = example_cd!("complete")]
    #[doc = derive_ref!("complete")]
    pub fn complete<C, F: Completer<C>>(self, completer: F) -> WithComplete<Positional<T>, F, C>
    where
        Self: Sized,
    {
        WithComplete {
            inner: self,
            ctr: completer,
            ctx: PhantomData,
        }
    }
}
impl<T> Leaf for Positional<T> {}

impl<T> Positional<T> {
    /// Add a help message for this positional item
    ///
    /// `bpaf` displays the message in the `--help` output.
    ///
    #[doc = example_cd!("positional")]
    #[doc = derive_ref!("help")]
    pub fn help(mut self, help: &'static str) -> Self {
        self.help = Some(help);
        self
    }
}

/// Parser wrapped with a shell completion function
///
/// Created with [`Argument::complete`], [`Positional::complete`] or
/// [`Anything::complete`](crate::api::primitives::Anything::complete)
pub struct WithComplete<P, F, C> {
    pub(crate) inner: P,
    pub(crate) ctr: F,
    pub(crate) ctx: PhantomData<C>,
}

impl<P, F, C> Parser for WithComplete<P, F, C>
where
    P: Parser,
    F: Completer<C>,
{
    type Output = P::Output;
    async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<P::Output, Error> {
        self.inner
            .eval(ctx.clone())
            .await
            .map_err(|err| complete_value(err, &self.ctr, &ctx))
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        self.inner.visit(visitor)
    }
}

impl<P: Leaf, F, C> Leaf for WithComplete<P, F, C> {}

/// Implementation details for the `Argument` parser
///
/// To make it optimal in the most common case scenarios we need a trait
/// to deal with less common ones.
///
/// _Pay no attention to man behind the curtain._
pub trait ArgumentLike: Parser + Sized {
    /// Require the value to be attached to the name with `=`
    ///
    #[doc = example_cd!("argument_modifiers")]
    fn adjacent(self) -> Self;

    /// Accept values that start with `-`
    ///
    #[doc = example_cd!("argument_modifiers")]
    fn negative_lit(self) -> NegArgument<Self> {
        NegArgument { inner: self }
    }

    /// Run a handler when the name is present but the value is missing
    ///
    #[doc = example_cd!("argument_modifiers")]
    fn on_missing_value<F: Fn() -> Result<Self::Output, String>>(
        self,
        handler: F,
    ) -> OnMissingValue<Self, F> {
        OnMissingValue { arg: self, handler }
    }
}

impl<T> ArgumentLike for BasicArgument<T>
where
    T: FromStr + 'static,
    <T as std::str::FromStr>::Err: std::fmt::Display,
{
    fn adjacent(mut self) -> Self {
        self.adjacent = true;
        self
    }
}

impl<P> ArgumentLike for NegArgument<P>
where
    P: ArgumentLike,
    P::Output: FromStr + 'static,
    <P::Output as std::str::FromStr>::Err: std::fmt::Display,
{
    fn adjacent(self) -> Self {
        NegArgument {
            inner: self.inner.adjacent(),
        }
    }
}

impl<P, F> ArgumentLike for OnMissingValue<P, F>
where
    P: ArgumentLike,
    F: Fn() -> Result<P::Output, String>,
{
    fn adjacent(self) -> Self {
        OnMissingValue {
            arg: self.arg.adjacent(),
            handler: self.handler,
        }
    }
}

/// How a positional parser treats the `--` separator
#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) enum DDash {
    /// Accept operands on both sides of `--`, default behavior
    Unrestricted,
    /// Accept operands only to the right of `--`, `Positional::strict()`
    Strict,
    /// Accept operands only to the left of `--`, `Positional::non_strict()`
    NonStrict,
}

/// A parser for positional items - parses operands using [`FromStr`]
///
#[doc = example_cd!("positional")]
pub struct Positional<T> {
    pub(crate) metavar: Metavar,
    pub(crate) help: Option<&'static str>,
    pub(crate) mode: DDash,
    ctx: PhantomData<T>,
}

/// Parse a positional item - an operand on the command line
///
#[doc = example_cd!("positional")]
#[doc = derive_ref!("positional")]
pub fn positional<T: 'static>(metavar: &'static str) -> Positional<T> {
    Positional {
        metavar: Metavar(metavar),
        ctx: PhantomData,
        help: None,
        mode: DDash::Unrestricted,
    }
}

impl<T: 'static> Positional<T> {
    /// Make the parser only accept operands separated by a `--` marker
    ///
    #[doc = example_cd!("strict")]
    #[doc = derive_ref!("strict")]
    pub fn strict(mut self) -> Self {
        self.mode = DDash::Strict;
        self
    }

    /// Make the parser only accept operands to the left of the `--` marker
    ///
    /// Essentially the inverse of [`Positional::strict`]. Can be used to ensure
    /// strict and non-strict positionals never conflict with each other.
    ///
    #[doc = example_cd!("non_strict")]
    #[doc = derive_ref!("non_strict")]
    pub fn non_strict(mut self) -> Self {
        self.mode = DDash::NonStrict;
        self
    }

    /// Switch the parser into POSIX mode - after the first operand named items are rejected
    ///
    #[doc = example_cd!("posix")]
    #[doc = derive_ref!("posix")]
    pub fn posix(self) -> PosixPos<T> {
        PosixPos { pos: self }
    }
}

fn problem_at_pos(ctx: &Ctx, p: Problem) -> Error {
    Error::Problem(ctx.cursor().get(), p)
}

impl<T> Parser for Positional<T>
where
    T: FromStr + 'static,
    <T as std::str::FromStr>::Err: std::fmt::Display,
{
    type Output = T;
    async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<T, Error> {
        let res = ctx.parse_pos(self.help, self.metavar, self.mode).await?;

        let Some(os) = res else {
            let item = MissingItem::Pos { meta: self.metavar };
            return Err(Error::missing(item));
        };
        let cursor = ctx.cursor().get();
        match self.mode {
            DDash::Strict if !ctx.strict_pos.get() => {
                let problem = Problem::NotStrict {
                    metavar: self.metavar,
                    string: os.to_string_lossy().into_owned(),
                };
                Err(Error::Problem(cursor, problem))
            }
            DDash::NonStrict if ctx.strict_pos.get() => {
                let problem = Problem::NonStrictAfterDDash {
                    metavar: self.metavar,
                    string: os.to_string_lossy().into_owned(),
                };
                Err(Error::Problem(cursor, problem))
            }
            _ => parse_os_str(os).map_err(|p| Error::Problem(cursor, p)),
        }
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        let item = Item::Positional(PositionalItem {
            meta: self.metavar,
            help: self.help,
            strict: self.mode == DDash::Strict,
        });
        visitor.item(item);
    }
}

// The behavior is formally defined by The Open Group Base Specifications (POSIX.1-2024 / IEEE Std 1003.1).
// The POSIX Utility Syntax Guidelines
// In Chapter 12: Utility Conventions, specifically Guideline 9, the standard states:
//     Guideline 9: All options should precede operands on the command line.
/// Parser for a [`positional`] item with a POSIX restriction
///
/// Once this parser succeeds - `bpaf` treats any remaining items as positional
///
/// Created with [`Positional::posix`]
pub struct PosixPos<T> {
    pos: Positional<T>,
}

impl<T> Parser for PosixPos<T>
where
    T: 'static + FromStr,
    <T as std::str::FromStr>::Err: std::fmt::Display,
{
    type Output = T;

    async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<Self::Output, Error> {
        let r = self.pos.eval(ctx.clone()).await?;
        ctx.strict_pos.set(true);
        Ok(r)
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        Parser::visit(&self.pos, visitor)
    }
}

impl<T: 'static> PosixPos<T> {
    /// Mark a POSIX [`positional`] parser as strict
    ///
    /// **The POSIX restriction makes this method redundant:
    /// [`Positional::strict`] requires operands after the `--` separator, at
    /// which point the POSIX restriction has no effect.**
    ///
    #[doc = example_cd!("strict")]
    #[doc = derive_ref!("strict")]
    pub fn strict(self) -> Self {
        let pos = self.pos.strict();
        PosixPos { pos }
    }
}

/// Make a parser that produces a fixed value
///
#[doc = example_cd!("pure")]
#[doc = derive_ref!("pure")]
pub fn pure<T: Clone + 'static>(value: T) -> Pure<T> {
    Pure { value }
}

/// A parser that produces a fixed value
///
#[doc = example_cd!("pure")]
///
/// Created with [`pure`]
pub struct Pure<T> {
    value: T,
}

impl<T: 'static + Clone> Parser for Pure<T> {
    type Output = T;
    async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<T, Error> {
        let id = ctx.shared.current_task.borrow().id;
        let scope = Scope {
            start: id,
            end: Id(id.0 + 1),
        };
        ctx.early_exit.borrow_mut().insert(scope);
        r#yield().await;
        ctx.early_exit.borrow_mut().remove(&scope);

        Ok(self.value.clone())
    }

    fn visit<'a>(&'a self, _: &mut dyn Visitor<'a>) {}
}

/// Make a parser that produces a value from a closure call
///
#[doc = example_cd!("pure_with")]
#[doc = derive_ref!("pure_with")]
pub fn pure_with<T, F, E>(act: F) -> PureWith<F>
where
    F: Fn() -> Result<T, E>,
    E: ToString,
{
    PureWith { act }
}

/// A parser that produces a value by calling a closure
///
#[doc = example_cd!("pure_with")]
///
/// Created with [`pure_with`]
pub struct PureWith<F> {
    pub(crate) act: F,
}

impl<T: 'static, E: ToString + 'static, F: Fn() -> Result<T, E>> Parser for PureWith<F> {
    type Output = T;
    async fn eval<'p>(&'p self, ctx: crate::Ctx<'p>) -> Result<T, Error> {
        let id = ctx.shared.current_task.borrow().id;
        let scope = Scope {
            start: id,
            end: Id(id.0 + 1),
        };
        ctx.early_exit.borrow_mut().insert(scope);
        r#yield().await;
        ctx.early_exit.borrow_mut().remove(&scope);
        (self.act)().map_err(|err| {
            let problem = Problem::Dynamic {
                err: err.to_string(),
            };
            Error::Problem(ctx.cursor().get(), problem)
        })
    }

    fn visit<'a>(&'a self, _visitor: &mut dyn crate::Visitor<'a>) {}
}

/// Capture all remaining unrecognized/unparsed items
///
#[doc = example_cd!("leftovers")]
pub fn leftovers<T>() -> Leftovers<T> {
    Leftovers { ctx: PhantomData }
}

/// A parser that captures all remaining unrecognized/unparsed items
///
/// Created with [`leftovers`]
pub struct Leftovers<T> {
    ctx: PhantomData<T>,
}

impl<T> Parser for Leftovers<T>
where
    T: FromStr + 'static,
    <T as std::str::FromStr>::Err: std::fmt::Display,
{
    type Output = Vec<T>;

    async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<Self::Output, Error> {
        let ctx = ctx.clone();

        let id = ctx.shared.current_task.borrow().id;
        let scope = Scope {
            start: id,
            end: Id(id.0 + 1),
        };
        ctx.early_exit.borrow_mut().insert(scope);
        r#yield().await;
        ctx.early_exit.borrow_mut().remove(&scope);
        let start = ctx.cursor().get();
        let leftovers = if matches!(
            &*ctx.shared.wakeup_reason.borrow(),
            Reason::Kill(KillReason::NoMatchingInput)
        ) {
            ctx.cursor().set(ctx.shared.args.len());
            ctx.consume(ctx.shared.args.len() - start);
            &ctx.shared.args.items[start as usize..]
        } else {
            return Ok(Vec::new());
        };

        let mut out = Vec::with_capacity(leftovers.len());

        for (pos, os) in (start..).zip(leftovers) {
            match parse_os_str(os) {
                Ok(v) => out.push(v),
                Err(problem) => return Err(Error::Problem(pos, problem)),
            }
        }

        Ok(out)
    }

    fn visit<'a>(&'a self, visitor: &mut dyn Visitor<'a>) {
        if visitor.identify() == VKind::Usage {
            visitor.item(Item::Rendered {
                text: Cow::Borrowed("..."),
            });
        }
    }
}

/// Parser exit that stops parser execution at some scope
///
/// `Exit` created with [`Exit::failure`] or [`Exit::success`], useful for custom error
/// messages or things like custom `--version` flags, designed to be used with [`Parser::or_exit`] and
/// [`Parser::then_exit`]
///
/// `Exit` created with [`Exit::current_parser`] stops the nearest enclosing parser
pub struct Exit<T>(pub(crate) InnerExit<T>);

pub(crate) enum InnerExit<T> {
    Whole { code: i32, msg: Styled },
    Current { value: T },
}

impl<T: 'static> Exit<T> {
    pub(crate) fn run_inner(self, ctx: Ctx) -> Result<T, Error> {
        match self.0 {
            InnerExit::Whole { code, msg } => {
                let failure = if code == 0 {
                    ParseFailure::Stdout(msg)
                } else {
                    ParseFailure::Stderr(msg)
                };
                Err(Error::Final(failure))
            }
            InnerExit::Current { value } => {
                ctx.shared.stop.set(true);
                Ok(value)
            }
        }
    }

    /// Create a failing exit with a custom error message
    ///
    /// Prints `msg` to `stderr` and terminates with exit code `1`. Use with
    /// [`Parser::then_exit`] or [`Parser::or_exit`]. See [`Parser::then_exit`]
    /// for more details.
    pub fn failure(msg: impl Into<Styled>) -> Exit<T> {
        Exit(InnerExit::Whole {
            code: 1,
            msg: msg.into(),
        })
    }

    /// Create a successful exit with a custom message
    ///
    /// Prints `msg` to `stdout` and terminates with exit code `0`. Use with
    /// [`Parser::then_exit`] or [`Parser::or_exit`], for example for a custom
    /// `--version` flag. See [`Parser::then_exit`] for more details.
    pub fn success(msg: impl Into<Styled>) -> Exit<T> {
        Exit(InnerExit::Whole {
            code: 0,
            msg: msg.into(),
        })
    }
}

impl<T> Exit<T> {
    /// Stop the current parser scope and produce a value
    ///
    /// Produces `value` as the output of the [`Parser::then_exit`] or
    /// [`Parser::or_exit`] parser that returned this `Exit`, without printing
    /// output or exiting the process. Stops the nearest enclosing parser
    /// execution from consuming further input; remaining command line items
    /// stay available to outer parsers. Pending sibling parsers are terminated
    /// with "no more input". Enclosing combinators still follow their usual
    /// success rules.
    ///
    #[doc = example_cd!("current_parser")]
    pub fn current_parser(value: T) -> Self {
        Exit(InnerExit::Current { value })
    }
}

/// Parser that always fails with a custom error message
///
/// Created with [`fail`], useful for custom error messages or things like
/// custom `--version` flags, designed to be used with [`Parser::or_exit`] and
/// [`Parser::then_exit`]
pub struct Fail<T> {
    ctx: PhantomData<T>,
    msg: &'static str,
}

/// Fail with a custom error message
///
#[doc = example_cd!("fail")]
pub fn fail<T>(msg: &'static str) -> Fail<T> {
    Fail {
        ctx: PhantomData,
        msg,
    }
}

impl<T: 'static> Parser for Fail<T> {
    type Output = T;

    fn eval<'p>(&'p self, ctx: Ctx<'p>) -> impl Future<Output = Result<Self::Output, Error>> + 'p {
        let pos = ctx.cursor().get();
        let err = Error::Problem(
            pos,
            Problem::Dynamic {
                err: self.msg.to_string(),
            },
        );
        std::future::ready(Err(err))
    }

    fn visit<'a>(&'a self, _: &mut dyn Visitor<'a>) {}
}
