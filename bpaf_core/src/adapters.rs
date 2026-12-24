//! Adapters that implement functionality used by the [`Parser`] trait
use crate::{
    Ctx, Error, Exit, Item, Kind, Lit, Literal, Name, ParseFailure, Parser, Problem, RawCtx, VKind,
    Visited,
    args::Args,
    complete::handle_subparser_complete,
    error::MissingItem,
    info::*,
    macros::{derive_ref, example_cd},
    traits::{BoxParser, Leaf, VisitGroup},
    visitors::{CommandItem, SectionItem},
};
use std::{borrow::Cow, marker::PhantomData};

/// Parser that applies a transformation to the value of the inner parser
///
/// Created with [`Parser::map`]
pub struct Map<P, F, R> {
    pub(crate) inner: P,
    pub(crate) map: F,
    pub(crate) ctx: PhantomData<R>,
}

impl<T: 'static, P: Parser<Output = T>, R: 'static, F: Fn(T) -> R> Parser for Map<P, F, R> {
    type Output = R;
    async fn eval<'p>(&'p self, ctx: crate::Ctx<'p>) -> Result<R, crate::Error> {
        let t = self.inner.eval(ctx).await?;
        Ok((self.map)(t))
    }

    fn visit<'a>(&'a self, visitor: &mut dyn crate::Visitor<'a>) {
        self.inner.visit(visitor);
    }
}
impl<P: Leaf, F, R> Leaf for Map<P, F, R> {}

pub(crate) enum Optionality<T> {
    /// Value was produced by parsing something
    Parsed(T),
    /// Value was produced with no changes to the arguments
    Summoned(T),
    /// Error indicates that an item is missing and it CAN be caught
    Missing(Error),
    /// Some other error - it can't be caught
    Failed(Error),
}

#[inline(always)]
pub(crate) async fn optional<'p, T: 'static>(
    ctx: crate::Ctx<'p>,
    parser: &'p impl Parser<Output = T>,
    restore_to: &mut Option<u32>,
) -> Optionality<T> {
    let before = ctx.shared.current_task.borrow().consumed;
    let (handle, scope) = ctx.scoped_spawn(parser, Kind::Sum);
    if let Some(restore) = restore_to {
        let after = ctx.shared.next_free.get();
        assert!(
            after <= *restore,
            "scoped_spawn allocated IDs {after} past restore target {}",
            *restore
        );
        ctx.shared.next_free.set(*restore);
    }
    ctx.early_exit.borrow_mut().insert(scope);
    ctx.wait_for_children().await;
    ctx.early_exit.borrow_mut().remove(&scope);
    let stalled = ctx.shared.current_task.borrow().consumed == before;
    match handle.take() {
        Ok(v) if stalled => Optionality::Summoned(v),
        Ok(v) => Optionality::Parsed(v),
        Err(Error::Missing(i)) => {
            if stalled {
                Optionality::Missing(Error::Missing(i))
            } else {
                Optionality::Failed(Error::Problem(
                    ctx.cursor().get(),
                    Problem::Dynamic { err: i.to_string() },
                ))
            }
        }
        Err(e) => Optionality::Failed(e),
    }
}

/// Parser that makes the value of the inner parser optional
///
/// Created with [`Parser::optional`]
pub struct Optional<P> {
    pub(crate) inner: P,
    pub(crate) catch: bool,
}
impl<P: Parser> Parser for Optional<P> {
    type Output = Option<P::Output>;
    async fn eval<'p>(&'p self, ctx: crate::Ctx<'p>) -> Result<Option<P::Output>, Error> {
        let mut none = None;
        match optional(ctx.clone(), &self.inner, &mut none).await {
            Optionality::Parsed(v) | Optionality::Summoned(v) => Ok(Some(v)),
            Optionality::Missing(_) => Ok(None),
            Optionality::Failed(e) if self.catch => {
                ctx.shared.current_task.borrow_mut().consumed = 0;
                if let crate::Error::Problem(_, ref problem) = e {
                    let pos = ctx.cursor().get();
                    let msg = problem.to_string();
                    let cur = ctx.shared.current_task.borrow();
                    ctx.shared
                        .conflicts
                        .borrow_mut()
                        .push(crate::Conflict::Caught {
                            pos,
                            msg,
                            id: cur.id,
                            global: cur.global,
                        });
                }
                Ok(None)
            }
            Optionality::Failed(e) => Err(e),
        }
    }

    fn visit<'a>(&'a self, visitor: &mut dyn crate::Visitor<'a>) {
        visitor.push_group(VisitGroup::Optional);
        self.inner.visit(visitor);
        visitor.pop_group();
    }
}
impl<P: Leaf> Leaf for Optional<P> {}

impl<P: Leaf> Optional<P> {
    pub fn catch(mut self) -> Self {
        self.catch = true;
        self
    }
}

/// A top level parser with associated description
///
/// Created with [`Parser::to_options`]
///
#[doc = example_cd!("to_options")]
pub struct OptionParser<T> {
    pub(crate) inner: BoxParser<T>,
    pub(crate) info: Info,
}

impl<T: 'static> OptionParser<T> {
    /// Run the parser on the supplied arguments and return the parsed value or a [`ParseFailure`]
    ///
    /// Accepts any type that converts into [`Args`]. Prints no output and
    /// never terminates the process; parse errors, help and version requests,
    /// and autocomplete results all return as a [`ParseFailure`].
    ///
    /// Use [`ParseFailure::unwrap_stdout`] and
    /// [`ParseFailure::unwrap_stderr`] to extract rendered text in tests.
    ///
    /// # Errors
    ///
    /// Returns [`ParseFailure`] when parsing fails or when the arguments
    /// request help, version, or completion output.
    pub fn run_inner(&self, args: impl Into<Args>) -> Result<T, ParseFailure> {
        let mut help_place = None;
        let help = self.info.help_parser(&mut help_place);

        let mut args = args.into();
        args.check_complete()?;

        let ctx = RawCtx::new(&args, help, self);
        Ok(self.run_in_ctx(false, ctx)?)
    }

    /// Run the parser on the process command line arguments and return the parsed value
    ///
    /// Reads arguments with [`std::env::args_os`] and passes them to
    /// [`OptionParser::run_inner`]. On success returns the parsed value. On
    /// failure prints the rendered diagnostic, help, version, or completion
    /// output to stdout and terminates the process with the corresponding exit
    /// code.
    ///
    /// Use [`OptionParser::run_inner`] to receive errors instead of exiting.
    pub fn run(&self) -> T {
        match self.run_inner(std::env::args_os()) {
            Ok(r) => r,
            Err(e) => {
                let mut cs = Some(self.info.colorscheme);
                if !std::io::IsTerminal::is_terminal(&std::io::stdout()) {
                    cs = None;
                }
                let text = match &e {
                    ParseFailure::Stdout(raw) => &raw.with_cs(cs, self.info.max_width),
                    ParseFailure::Stderr(raw) => &raw.with_cs(cs, self.info.max_width),
                    ParseFailure::Console(o) => o,
                };
                print!("{text}");
                std::process::exit(e.exit_code())
            }
        }
    }

    fn run_in_ctx<'p>(&'p self, lazy: bool, ctx: crate::Ctx<'p>) -> Result<T, Error> {
        let scope_start = ctx.shared.next_free.get();
        let no_input = ctx.shared.args.len() == ctx.cursor().get();
        let result = ctx.run_inner_executor(lazy, &self.inner, Some(&self.info), scope_start);
        if self.info.fallback_to_usage && no_input && matches!(&result, Err(Error::Missing(_))) {
            Err(Error::Final(ctx.render_help(crate::Help::Brief)))
        } else {
            result
        }
    }

    /// Turn the parser into a subcommand
    ///
    /// The subcommand appears in the parent help output under "Available
    /// commands" and gets its own help page. Use [`Command::help`],
    /// [`Command::short`] and [`Command::long`] to customize it.
    ///
    #[doc = example_cd!("command")]
    pub fn command(self, name: impl Into<Cow<'static, str>>) -> Command<T> {
        let name = Lit(Name::Long(name.into()));
        Command {
            names: Literal {
                names: vec![name],
                help: self.info.descr,
                env: Vec::new(),
                has_env: PhantomData,
            },
            inner: self,
            lazy: false,
        }
    }

    /// Set the text shown between the usage line and the options list
    ///
    /// The text can contain multiple lines and blank lines.
    ///
    #[doc = example_cd!("help_text")]
    pub fn header(mut self, text: &'static str) -> Self {
        self.info.header = Some(text);
        self
    }

    /// Set the description of the program shown before the usage line
    ///
    /// The text can contain multiple lines and blank lines.
    ///
    #[doc = example_cd!("help_text")]
    pub fn descr(mut self, text: &'static str) -> Self {
        self.info.descr = Some(text);
        self
    }

    /// Set the text shown after the options list
    ///
    /// The text can contain multiple lines and blank lines.
    ///
    #[doc = example_cd!("help_text")]
    pub fn footer(mut self, text: &'static str) -> Self {
        self.info.footer = Some(text);
        self
    }

    /// Add a `--version` flag that prints the supplied version and exits
    ///
    /// The flag also has a hidden `-V` alias. The derive API enables the same
    /// flag with the `version` annotation, with no argument it uses
    /// `env!("CARGO_PKG_VERSION")`.
    ///
    #[doc = example_cd!("version")]
    pub fn version(mut self, text: &'static str) -> Self {
        let parser = crate::short('V')
            .long("version")
            .help("Prints version information")
            .req_flag(())
            .hide_usage()
            .then_exit(move |_| Exit::success(format!("Version: {text}")));
        self.inner = self.inner.or_else(parser).into_box();
        self
    }

    /// Replace the generated usage line with the supplied text
    ///
    #[doc = example_cd!("usage")]
    pub fn usage(mut self, text: &'static str) -> Self {
        self.info.usage = Some(text);
        self
    }

    /// Print the help message when the parser finds no arguments at all and
    /// fails with a missing item
    ///
    /// Without this method the parser reports the missing item as an error.
    ///
    #[doc = example_cd!("usage")]
    pub fn fallback_to_usage(mut self) -> Self {
        self.info.fallback_to_usage = true;
        self
    }

    /// Run a parallel parser, discarding the result
    ///
    /// It is more efficient to use [`Parser::and_also`] directly. See [`Parser::and_also`] for more
    /// details.
    ///
    /// If you have to use it with multiple parsers - combine them before passing to
    /// [`OptionParser::and_also`]:
    ///
    /// ```ignore
    /// // BAD: adds multiple indirection levels
    /// let bad = option_parser.and_also(parser_a).and_also(parser_b);
    ///
    /// // GOOD: adds less indirection levels
    /// let good = option_parser.and_also(parser_a.and_also(parser_b));
    /// ```
    pub fn and_also(mut self, other: impl Parser<Output = ()> + 'static) -> Self {
        self.inner = self.inner.and_also(other).into_box();
        self
    }
}

impl<T: 'static> Visited for OptionParser<T> {
    fn visit<'a>(&'a self, visitor: &mut dyn crate::Visitor<'a>) {
        visitor.option_parser(&self.info, &self.inner);
    }
}

impl<T: 'static> Command<T> {
    /// Allow the parser to continue after this command
    ///
    /// Items not consumed by the command remain available to parsers outside
    /// it.
    ///
    #[doc = example_cd!("lazy")]
    #[doc = derive_ref!("lazy")]
    pub fn lazy(mut self) -> Self {
        self.lazy = true;
        self
    }

    /// Add a long alias (`--alias`) to the command
    ///
    #[doc = example_cd!("command")]
    pub fn long(mut self, name: impl Into<Cow<'static, str>>) -> Self {
        let lit = Lit(Name::Long(name.into()));
        self.names.names.push(lit);
        self
    }

    /// Add a short alias (`-a`) to the command
    ///
    #[doc = example_cd!("command")]
    pub fn short(mut self, name: char) -> Self {
        let lit = Lit(Name::Short(name));
        self.names.names.push(lit);
        self
    }
}

impl<T: 'static> Parser for Command<T> {
    type Output = T;
    async fn eval<'p>(&'p self, ctx: crate::Ctx<'p>) -> Result<T, Error> {
        let res = ctx.parse_literal(&self.names).await?;
        if res.is_none() {
            let missing = MissingItem::Cmd {
                _value: self.names.names[0].clone(),
            };
            return Err(Error::missing(missing));
        };
        // TODO - can use value returned in `res` here
        let Some(Lit(Name::Long(n))) = self.names.names.first().as_ref() else {
            unreachable!("For commands first name should always be a long one, by construction");
        };

        let inner = ctx.fork(Some(n.as_ref()), &self.inner);
        // cursor is now shared between ctx and inner;
        // save position, advance past trigger, run inner, then restore
        let saved = ctx.cursor().get();
        ctx.cursor().set(saved + 1);
        let res = self.inner.run_in_ctx(self.lazy, inner.clone());
        ctx.consume(ctx.cursor().get() - saved - 1);
        ctx.cursor().set(saved);
        let res = res.map_err(handle_subparser_complete);
        res.map_err(Error::finalize_problems)
    }

    fn visit<'a>(&'a self, visitor: &mut dyn crate::Visitor<'a>) {
        let item = Item::Command(CommandItem {
            names: &self.names.names,
            help: self.names.help,
            inner: &self.inner,
        });
        visitor.item(item);
    }
}

impl<T> Leaf for Command<T> {}

/// Subcommand parser
///
/// Created with [`OptionParser::command`]
pub struct Command<T> {
    names: Literal,
    inner: OptionParser<T>,
    lazy: bool,
}

impl<T> Command<T> {
    /// Set the text shown for this command in the parent command list
    ///
    #[doc = example_cd!("command")]
    pub fn help(mut self, help: &'static str) -> Self {
        self.names.help = Some(help);
        self
    }
}

/// Parser that applies a fallible transformation to the value of the inner parser
///
/// Created with [`Parser::parse`]
pub struct Parse<P, F, E, R> {
    pub(crate) ctx: PhantomData<(F, E, R)>,
    pub(crate) inner: P,
    pub(crate) f: F,
}

impl<P: Leaf, F, E, R> Leaf for Parse<P, F, E, R> {}

impl<P, F, E, R> Parser for Parse<P, F, E, R>
where
    R: 'static,
    P: Parser,
    F: Fn(P::Output) -> Result<R, E>,
    E: ToString,
{
    type Output = R;
    async fn eval<'p>(&'p self, ctx: crate::Ctx<'p>) -> Result<R, Error> {
        let t = self.inner.eval(ctx.clone()).await?;
        match (self.f)(t) {
            Ok(r) => Ok(r),
            Err(error) => Err(Error::Problem(
                ctx.leaf_cursor(),
                Problem::Parse {
                    value: ctx
                        .current_value
                        .borrow()
                        .as_ref()
                        .map(|v| v.to_string_lossy().into_owned()),
                    error: error.to_string(),
                },
            )),
        }
    }

    fn visit<'a>(&'a self, visitor: &mut dyn crate::Visitor<'a>) {
        self.inner.visit(visitor)
    }
}

/// Parser that validates the value of the inner parser
///
/// Created with [`Parser::guard`]
pub struct Guard<P, F> {
    pub(crate) inner: P,
    pub(crate) check: F,
    pub(crate) message: &'static str,
}

impl<P: Parser, F: Fn(&P::Output) -> bool> Parser for Guard<P, F> {
    type Output = P::Output;
    async fn eval<'p>(&'p self, ctx: crate::Ctx<'p>) -> Result<Self::Output, Error> {
        let r = self.inner.eval(ctx.clone()).await?;

        if (self.check)(&r) {
            Ok(r)
        } else {
            Err(Error::Problem(
                ctx.leaf_cursor(),
                Problem::GuardFailed {
                    message: self.message,
                    range: ctx.leaf_consumed(),
                },
            ))
        }
    }

    fn visit<'a>(&'a self, visitor: &mut dyn crate::Visitor<'a>) {
        self.inner.visit(visitor)
    }
}

/// Parser that hides the inner parser from parts of the help output
///
/// Created with [`Parser::hide`] or [`Parser::hide_usage`]
pub struct Hide<P> {
    pub(crate) inner: P,
    pub(crate) only_usage: bool,
}

impl<P: Parser> Parser for Hide<P> {
    type Output = P::Output;
    fn eval<'p>(&'p self, ctx: crate::Ctx<'p>) -> impl Future<Output = Result<P::Output, Error>> {
        self.inner.eval(ctx)
    }

    fn visit<'a>(&'a self, visitor: &mut dyn crate::Visitor<'a>) {
        if self.only_usage && visitor.identify() != VKind::Usage {
            self.inner.visit(visitor);
        }
    }
}

impl<P: Leaf> Leaf for Hide<P> {}

/// Replace how this parser renders in the "Usage" line
///
/// Created with [`Parser::custom_usage`]
pub struct CustomUsage<P> {
    pub(crate) inner: P,
    pub(crate) usage: &'static str,
}

impl<P: Parser> Parser for CustomUsage<P> {
    type Output = P::Output;
    fn eval<'p>(&'p self, ctx: crate::Ctx<'p>) -> impl Future<Output = Result<P::Output, Error>> {
        self.inner.eval(ctx)
    }

    fn visit<'a>(&'a self, visitor: &mut dyn crate::Visitor<'a>) {
        match visitor.identify() {
            VKind::Usage if !self.usage.is_empty() => visitor.item(Item::Rendered {
                text: Cow::Borrowed(self.usage),
            }),
            VKind::Usage => {}
            _ => self.inner.visit(visitor),
        }
    }
}

impl<P: Leaf> Leaf for CustomUsage<P> {}
/// Parser that produces a fallback value when the inner parser fails to find
/// its item
///
/// Created with [`Parser::fallback`]
pub struct Fallback<T: 'static, P> {
    pub(crate) inner: P,
    pub(crate) value: T,
    pub(crate) pprint: Option<fn(&T) -> String>,
}

impl<T, P: Leaf> Leaf for Fallback<T, P> {}
impl<T: 'static + Clone, P: Parser<Output = T>> Parser for Fallback<T, P> {
    type Output = T;
    async fn eval<'p>(&'p self, ctx: crate::Ctx<'p>) -> Result<T, Error> {
        match self.inner.eval(ctx).await {
            Err(Error::Missing(_)) => Ok(self.value.clone()),
            otherwise => otherwise,
        }
    }

    fn visit<'a>(&'a self, visitor: &mut dyn crate::Visitor<'a>) {
        visitor.push_group(VisitGroup::Optional);
        self.inner.visit(visitor);
        if let Some(f) = self.pprint
            && matches!(visitor.identify(), crate::VKind::Help)
        {
            visitor.item(Item::Rendered {
                text: Cow::Owned(f(&self.value)),
            });
        }
        visitor.pop_group();
    }
}

impl<T: 'static + std::fmt::Debug, P> Fallback<T, P> {
    /// Show the fallback value in the `--help` output using its [`Debug`] instance
    ///
    #[doc = example_cd!("fallback")]
    pub fn debug_fallback(mut self) -> Self {
        self.pprint = Some(|value| format!("\t[default: {:?}]", value));
        self
    }
}

impl<T: 'static + std::fmt::Display, P> Fallback<T, P> {
    /// Show the fallback value in the `--help` output using its [`Display`] instance
    ///
    #[doc = example_cd!("fallback")]
    pub fn display_fallback(mut self) -> Self {
        self.pprint = Some(|value| format!("\t[default: {}]", value));
        self
    }
}

impl<T, P> Fallback<T, P> {
    /// Show the fallback value in the `--help` output using a custom format
    ///
    /// For example `.format_fallback(|v| format!("{v}"))`.
    ///
    #[doc = example_cd!("fallback")]
    pub fn format_fallback(mut self, format: fn(&T) -> String) -> Self {
        self.pprint = Some(format);
        self
    }
}

/// Parser that produces a fallback value parsed from a string when the inner
/// parser fails to find its item
///
/// Created with [`Parser::fallback_str`]
pub struct FallbackStr<P> {
    pub(crate) inner: P,
    pub(crate) fallback: &'static str,
    pub(crate) pprint: Option<fn(&str) -> String>,
}
impl<P: Leaf> Leaf for FallbackStr<P> {}

impl<P> Parser for FallbackStr<P>
where
    P: Parser,
    P::Output: std::str::FromStr,
    <P::Output as std::str::FromStr>::Err: ToString,
{
    type Output = P::Output;

    async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<Self::Output, Error> {
        match self.inner.eval(ctx.clone()).await {
            Err(Error::Missing(_)) => match self.fallback.parse() {
                Ok(v) => Ok(v),
                Err(e) => Err(Error::Problem(
                    ctx.leaf_cursor(),
                    Problem::Dynamic { err: e.to_string() },
                )),
            },
            otherwise => otherwise,
        }
    }

    fn visit<'a>(&'a self, visitor: &mut dyn crate::traits::Visitor<'a>) {
        visitor.push_group(VisitGroup::Optional);
        self.inner.visit(visitor);
        if let Some(f) = self.pprint
            && matches!(visitor.identify(), crate::VKind::Help)
        {
            visitor.item(Item::Rendered {
                text: Cow::Owned(f(self.fallback)),
            });
        }
        visitor.pop_group();
    }
}

impl<P> FallbackStr<P> {
    /// Show the fallback value in the `--help` output using its [`Display`] instance
    ///
    #[doc = example_cd!("fallback_str")]
    pub fn display_fallback(mut self) -> Self {
        self.pprint = Some(|value| format!("\t[default: {}]", value));
        self
    }

    /// Show the fallback value in the `--help` output using its [`Debug`] instance
    ///
    #[doc = example_cd!("fallback_str")]
    pub fn debug_fallback(mut self) -> Self {
        self.pprint = Some(|value| format!("\t[default: {:?}]", value));
        self
    }

    /// Show the fallback value in the `--help` output using a custom format
    ///
    #[doc = example_cd!("fallback_str")]
    pub fn format_fallback(mut self, format: fn(&str) -> String) -> Self {
        self.pprint = Some(format);
        self
    }
}

/// Parser that calls a closure to produce a value when the inner parser fails
/// to find its item
///
/// Created with [`Parser::fallback_with`]
pub struct FallbackWith<P, F, E> {
    pub(crate) inner: P,
    pub(crate) fallback: F,
    pub(crate) ctx: PhantomData<E>,
}

impl<P: Leaf, F, E> Leaf for FallbackWith<P, F, E> {}
impl<P, F, E> Parser for FallbackWith<P, F, E>
where
    P: Parser,
    F: Fn() -> Result<P::Output, E>,
    E: ToString,
{
    type Output = P::Output;

    async fn eval<'p>(&'p self, ctx: crate::Ctx<'p>) -> Result<Self::Output, Error> {
        match self.inner.eval(ctx.clone()).await {
            Err(Error::Missing(_)) => match (self.fallback)() {
                Ok(v) => Ok(v),

                Err(e) => Err(Error::Problem(
                    ctx.leaf_cursor(),
                    Problem::Dynamic { err: e.to_string() },
                )),
            },
            otherwise => otherwise,
        }
    }

    fn visit<'a>(&'a self, visitor: &mut dyn crate::traits::Visitor<'a>) {
        visitor.push_group(VisitGroup::Optional);
        self.inner.visit(visitor);
        visitor.pop_group();
    }
}

/// Parser that groups the help output of the inner parser under a title
///
/// Created with [`Parser::group_help`]
pub struct Group<P> {
    pub(crate) inner: P,
    pub(crate) title: &'static str,
    pub(crate) descr: Option<&'static str>,
}

impl<P: Parser> Parser for Group<P> {
    type Output = P::Output;
    fn eval<'p>(&'p self, ctx: crate::Ctx<'p>) -> impl Future<Output = Result<P::Output, Error>> {
        self.inner.eval(ctx)
    }

    fn visit<'a>(&'a self, visitor: &mut dyn crate::Visitor<'a>) {
        visitor.item(Item::Section(SectionItem {
            title: self.title,
            descr: self.descr,
            inner: &self.inner,
        }));
    }
}

impl<P: Leaf> Leaf for Group<P> {}

/// Parser that returns the position of the item and the parsed value
///
/// Created with [`Parser::offset`]
pub struct WithOffset<P> {
    pub(crate) inner: P,
}

impl<P> Parser for WithOffset<P>
where
    P: Parser + Leaf,
{
    type Output = (Option<u32>, P::Output);
    async fn eval<'p>(&'p self, ctx: crate::Ctx<'p>) -> Result<(Option<u32>, P::Output), Error> {
        let t = self.inner.eval(ctx.clone()).await?;
        let consumed = ctx.shared.current_task.borrow().consumed > 0;
        Ok((consumed.then_some(ctx.cursor().get()), t))
    }

    fn visit<'a>(&'a self, visitor: &mut dyn crate::traits::Visitor<'a>) {
        self.inner.visit(visitor)
    }
}
impl<P: Leaf> Leaf for WithOffset<P> {}

/// Parser that exits when the inner parser succeeds
///
/// Created with [`Parser::then_exit`]
pub struct ThenExit<T, P: Parser> {
    pub(crate) inner: P,
    pub(crate) exit: Box<dyn Fn(P::Output) -> Exit<T>>,
}

impl<T: 'static, P: Parser> Parser for ThenExit<T, P> {
    type Output = T;
    async fn eval<'p>(&'p self, ctx: crate::Ctx<'p>) -> Result<T, Error> {
        match self.inner.eval(ctx.clone()).await {
            Ok(o) => (self.exit)(o).run_inner(ctx),
            Err(e) => Err(e),
        }
    }

    fn visit<'a>(&'a self, visitor: &mut dyn crate::traits::Visitor<'a>) {
        self.inner.visit(visitor);
    }
}
impl<T, P: Parser + Leaf> Leaf for ThenExit<T, P> {}

/// Parser that turns a failure of the inner parser into a custom exit
///
/// Created with [`Parser::or_exit`]
pub struct OrExit<P: Parser> {
    pub(crate) inner: P,
    pub(crate) exit: Box<dyn Fn(ParseFailure) -> Exit<P::Output>>,
}

impl<P: Parser> Parser for OrExit<P> {
    type Output = P::Output;
    async fn eval<'p>(&'p self, ctx: crate::Ctx<'p>) -> Result<Self::Output, Error> {
        match self.inner.eval(ctx.clone()).await {
            Err(e) => match (self.exit)(ParseFailure::from(e)).0 {
                crate::InnerExit::Whole { code, msg } => {
                    let msg = msg.clone();
                    Err(Error::Final(if code == 0 {
                        ParseFailure::Stdout(msg)
                    } else {
                        ParseFailure::Stderr(msg)
                    }))
                }
                crate::InnerExit::Current { value } => {
                    ctx.shared.stop.set(true);
                    Ok(value)
                }
            },
            ok => ok,
        }
    }
    fn visit<'a>(&'a self, visitor: &mut dyn crate::traits::Visitor<'a>) {
        self.inner.visit(visitor);
    }
}
impl<P: Parser + Leaf> Leaf for OrExit<P> {}

/// Parser that only accepts its item at the start of the command line
///
/// Created with [`Parser::anchor_start`]
pub struct AnchorStart<P> {
    pub(crate) inner: P,
}

impl<P: Parser> Parser for AnchorStart<P> {
    type Output = P::Output;

    async fn eval<'p>(&'p self, ctx: crate::Ctx<'p>) -> Result<P::Output, Error> {
        let inner = ctx.fork(None, &self.inner);
        let scope_start = inner.shared.next_free.get();
        let saved = ctx.cursor().get();

        let r = inner.run_inner_executor(true, &self.inner, None, scope_start);
        if r.is_err() {
            ctx.cursor().set(saved);
        }
        r
    }

    fn visit<'a>(&'a self, visitor: &mut dyn crate::Visitor<'a>) {
        let is_err = match visitor.identify() {
            VKind::Error => false,
            VKind::Usage | VKind::Help => true,
        };
        if is_err {
            // not really improving the error message
            self.inner.visit(visitor);
        }
    }
}

/// Parser that makes its items available in every subcommand
///
/// Created with [`Parser::global`]
pub struct Global<P> {
    pub(crate) inner: P,
}

impl<P: Parser> Parser for Global<P> {
    type Output = P::Output;

    async fn eval<'p>(&'p self, ctx: Ctx<'p>) -> Result<P::Output, Error> {
        ctx.shared.current_task.borrow_mut().global = true;
        let f = ctx.spawn(Kind::Prod, &self.inner);
        ctx.wait_for_children().await;
        f.take()
    }

    fn visit<'a>(&'a self, visitor: &mut dyn crate::Visitor<'a>) {
        visitor.push_group(VisitGroup::Global);
        self.inner.visit(visitor);
        visitor.pop_group();
    }
}
