//!  Shell completion
//!
//! 1. pick what parsers can possibly match the input
//! 2. set the wakeup reason accordingly - it should contain the
//!    name right away so we just use it
//! 3. wake up the tasks, they append the help to the name and produce
//!    the recovery reply error
//! 4. those errors are combined until the top level
//! 5. at the top level - something renders them to the console output

use std::{collections::BTreeMap, ffi::OsStr, fmt::Write as _, str::FromStr};

use crate::{
    Ctx, Error, Id, KillReason, Lit, Name, ParseFailure, Reason, Triggers,
    arg::{Adjacency, Arg},
    error::{CV, CvKind},
    macros::example_cd,
    pecking::PeckingOrder,
};

pub(crate) struct CompItem<'a> {
    value: &'a str,
    help: Option<&'a str>,
}

impl From<CV> for CompReply {
    fn from(value: CV) -> Self {
        // Values from check based parsers (`any()`) can only be expanded by an
        // explicit `.complete()` call, echoing them as-is is meaningless
        if matches!(value.kind, CvKind::ValueComplete) {
            return CompReply::default();
        }
        let ci = CompItem {
            value: &value.prefix_value,
            help: value.help,
        };
        let mut res = String::new();
        ci.render("", value.shell, &mut res);
        CompReply(res)
    }
}

impl CompItem<'_> {
    fn render(&self, prefix: &str, shell: ShellRender, buf: &mut String) {
        match shell {
            ShellRender::Test | ShellRender::DumbTab => self.render_simple(prefix, self.help, buf),
            ShellRender::Dumb => self.render_simple(prefix, None, buf),
            ShellRender::Zsh => self.render_zsh(prefix, buf),
        }
    }

    fn render_simple(&self, prefix: &str, help: Option<&str>, buf: &mut String) {
        struct Esc<'a>(&'a str, &'a str);
        impl std::fmt::Display for Esc<'_> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                for c in self.0.chars().chain(self.1.chars()) {
                    if c == '\n' {
                        f.write_char('\\')?;
                    }
                    f.write_char(c)?;
                }
                Ok(())
            }
        }
        _ = match help {
            Some(help) => writeln!(
                buf,
                "{v}\t{h}",
                v = Esc(prefix, self.value),
                h = Esc("", help)
            ),
            None => writeln!(buf, "{v}", v = Esc(prefix, self.value)),
        }
    }

    fn render_zsh(&self, prefix: &str, buf: &mut String) {
        /// There's two ways to pass descriptions to `compadd`. Both rely on
        /// passing an array via `-d` flag.
        /// You can pass either a variable name: `compadd -d descrs -- values`
        /// Or a literal array: `compadd -d '(descr1 descr2)'`.
        ///
        /// Both methods require some escaping. If you pass an array directly to `-d`
        /// `compadd` will use its internal parser: items are separated by space-ish
        /// symbols or comma. Quotes don't have special meaning.
        ///
        /// `Esc` escapes all the things `compadd` considers separators.
        struct Esc<'a>(&'a str, &'a str);

        impl std::fmt::Display for Esc<'_> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                for c in self.0.chars().chain(self.1.chars()) {
                    if c.is_whitespace() || c == ',' || c == ')' || c == '\'' {
                        f.write_char('\\')?;
                    }
                    f.write_char(c)?;
                }
                Ok(())
            }
        }

        _ = match self.help {
            Some(help) => writeln!(
                buf,
                "compadd -V bpaf -l -d '({val}\\ \\ --\\ {help})' -- {val}",
                help = Esc("", help),
                val = Esc(prefix, self.value)
            ),
            None => writeln!(
                buf,
                "compadd -V bpaf -- {val}",
                val = Esc(prefix, self.value)
            ),
        }
    }
}

/// A generated shell completion reply
///
/// Can contain multiple lines,
#[derive(Clone, Default, Debug)]
pub(crate) struct CompReply(pub(crate) String);

impl std::ops::Add for CompReply {
    type Output = Self;

    fn add(mut self, rhs: Self) -> Self::Output {
        self.0.push_str(&rhs.0);
        self
    }
}

/// What is the current shell
///
/// Several shells can share completion rendering mechanisms, but `Shell` is what we get
/// from a user and what is used to produce a completion stub.
#[derive(Debug, Copy, Clone)]
pub enum Shell {
    Test,
    Bash,
    Zsh,
    Fish,
    Nushell,
}

/// How to render shell completion
///
/// Several shells can share the same rendering mechanism, gets created from [`Shell`]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub(crate) enum ShellRender {
    /// Prefixes each line with a short description, but behaves like a `DumbTab` otherwise
    Test,
    /// For shells that can separate completed value from a hint - `fish` and `nu`
    DumbTab,
    /// Only render the completed value, never the help - used in shells like `bash`
    Dumb,
    /// Zsh specifically
    Zsh,
}

impl From<Shell> for ShellRender {
    fn from(value: Shell) -> Self {
        match value {
            Shell::Test => Self::Test,
            Shell::Bash => Self::Dumb,
            Shell::Zsh => Self::Zsh,
            Shell::Fish | Shell::Nushell => Self::DumbTab,
        }
    }
}

impl std::str::FromStr for Shell {
    type Err = ParseFailure;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "bash" => Ok(Self::Bash),
            "zsh" => Ok(Self::Zsh),
            "fish" => Ok(Self::Fish),
            "nushell" => Ok(Self::Nushell),
            _ => {
                let msg = format!("`{s}` is not a shell supported for completion"); // TODO - colors
                Err(ParseFailure::Stderr(msg.into()))
            }
        }
    }
}

impl Shell {
    /// render completion snippet for this shell for the app name
    pub fn render_for(self, name: &str) -> String {
        match self {
            Shell::Bash => format!(
                r#"_bpaf_{name}_dynamic_completion() {{
    mapfile -t COMPREPLY < <( BPAF_COMPLETE_REV=10 "${{COMP_WORDS[@]}}" 2>/dev/null )
}}
complete -o nosort -F _bpaf_{name}_dynamic_completion {name}
"#
            ),
            Shell::Zsh => format!(
                r#"#compdef {name}
eval "$( BPAF_COMPLETE_REV=7 "$words[@]" )"
"#
            ),
            Shell::Fish => format!(
                r#"function _bpaf_{name}_dynamic_completion
    set -l cmd (commandline -opc)
    set -l current (commandline -ct)
    env BPAF_COMPLETE_REV=9 $cmd $current 2>/dev/null
end

complete --command {name} --no-files --arguments '(_bpaf_{name}_dynamic_completion)'
"#
            ),
            Shell::Nushell => format!(
                r#"# Nushell 0.116+
def "nu-complete bpaf {name}" [place: record] {{
    let reply = (BPAF_COMPLETE_REV=11 ^"{name}" ...($place.command | skip 1) | complete)
    if $reply.exit_code != 0 {{ return null }}
    let items = $reply.stdout
        | str replace --all "\\\n" " "
        | lines
        | split column -n 2 (char tab) value description
        | where value != ""
    if ($items | is-empty) {{ return null }}
    {{completions: $items, options: {{sort: false, cache: false}}}}
}}

@complete "nu-complete bpaf {name}"
export extern "{name}" [...args]
"#,
                name = name.replace('\\', "\\\\").replace('"', "\\\""),
            ),
            Shell::Test => format!("dummy completion for app {name}"),
        }
    }

    pub(crate) fn from_rev(rev: usize) -> Result<Self, ParseFailure> {
        match rev {
            7 => Ok(Self::Zsh),
            8 => Ok(Self::Bash),
            9 => Ok(Self::Fish),
            10 => Ok(Self::Bash),
            11 => Ok(Self::Nushell),
            _ => {
                let msg = format!(
                    "Unsupported complete revision ({rev}), \
                    try to regenerate completion stub for your shell?"
                ); // TODO - colors
                Err(ParseFailure::Stderr(msg.into()))
            }
        }
    }
}

fn parse_rev(rev: &str) -> Result<usize, ParseFailure> {
    rev.parse().map_err(|_| {
        ParseFailure::stderr(format!(
            "Unsupported complete revision ({rev:?}), \
            try to regenerate completion stub for your shell?"
        ))
    })
}

impl crate::args::Args {
    #[inline(never)]
    pub(crate) fn check_complete(&mut self) -> Result<(), ParseFailure> {
        if let Ok(rev) = std::env::var("BPAF_COMPLETE_REV") {
            let rev = parse_rev(&rev)?;
            self.complete = Some(Shell::from_rev(rev)?);
            Ok(())
        } else if let Some(crate::arg::Arg::Named {
            name: Name::Long(name),
            value,
        }) = self.get(0).map(crate::arg::lex_os_arg)
            && let Some(shell) = name.strip_prefix("bpaf-complete-style-")
            && value.is_none()
            && self.items.len() == 1
        {
            let script = Shell::from_str(shell)?.render_for(&self.app);
            Err(ParseFailure::Console(script))
        } else {
            Ok(())
        }
    }
}

impl From<CompReply> for Error {
    fn from(value: CompReply) -> Self {
        Error::CompReply(value)
    }
}

/// Dump expand possible completions and dump them as CompReply
///
/// Can't keep intermediate representation in the error since it doesn't support
/// multiple of them. On the other hand, it's not needed.
pub(crate) fn complete_value<C, F: Completer<C>>(err: Error, completer: &F, ctx: &Ctx) -> Error {
    let Error::CompValue(CV {
        mut prefix_value,
        prefix_len,
        kind: CvKind::Value | CvKind::ValueComplete,
        help: _,
        shell,
        meta_only,
    }) = err
    else {
        return err;
    };
    let len = prefix_len as usize;
    if meta_only {
        prefix_value.clear();
    }

    let (name, vprefix) = prefix_value.split_at(len);
    render_completions(name, shell, completer.invoke(ctx, vprefix))
}
pub(crate) fn render_completions(
    name: &str,
    shell: ShellRender,
    vals: Vec<(String, Option<String>)>,
) -> Error {
    let mut buf = String::new();

    for (value, help) in vals {
        let ci = CompItem {
            value: &value,
            help: help.as_deref(),
        };
        ci.render(name, shell, &mut buf);
    }

    Error::CompReply(CompReply(buf))
}

#[derive(Debug, Clone)]
/// Potential completion request
///
/// For every completion request we look at all the active parsers and for every potentially
/// matching one generate a guess.
pub(crate) enum CReq<'a> {
    /// An attempt to complete this name
    Named { name: Name<'a> },

    /// An attempt to complete a named argument with a value
    ///
    /// So user typed `--name=VALUE`, `-n=VALUE` or `-nVALUE`, value can be incomplete
    NamedValue {
        name: Name<'a>,
        adj: Adjacency,
        value: &'a str,
    },

    /// An attempt to complete a positional value or a named value but the value is
    /// not adjacent to the name
    Value { value: &'a str },

    /// An attempt to complete a literal string
    Literal { name: Lit<'a> },
}

pub(crate) fn handle_subparser_complete(err: Error) -> Error {
    match err {
        Error::CompReply(CompReply(items)) => ParseFailure::Console(items).into(),
        Error::CompValue(cv) => ParseFailure::Console(CompReply::from(cv).0).into(),
        _ => err,
    }
}

/// Collect all the possible triggers that can fire given a possibly incomplete input
pub(crate) fn orders_by_prefix<'a, 'b>(
    arg: &Arg<'b>,
    triggers: &'a Triggers,
    strict_pos: bool,
) -> Vec<(CReq<'b>, &'a PeckingOrder)>
where
    'b: 'a,
{
    let mut out = Vec::new();
    match arg {
        Arg::Named {
            name: Name::Long(name_prefix),
            value: None,
        } => {
            for (name, order) in triggers.args.iter().chain(triggers.flags.iter()) {
                if let Name::Long(ln) = name
                    && ln.starts_with(name_prefix.as_ref())
                {
                    let req = CReq::Named { name: name.clone() };
                    out.push((req, order));
                }
            }
        }
        Arg::Named { name, value: None } => {
            let req = CReq::Named { name: name.clone() };
            if let Some(order) = triggers.args.get(name) {
                out.push((req.clone(), order));
            }

            if let Some(order) = triggers.flags.get(name) {
                out.push((req.clone(), order));
            }
        }
        Arg::Named {
            name,
            value: Some((adj, value)),
        } => {
            if let Some(order) = triggers.args.get(name)
                && let Some(value) = value.to_str()
            {
                let req = CReq::NamedValue {
                    name: name.clone(),
                    adj: *adj,
                    value,
                };
                out.push((req, order));
            }
        }
        Arg::Pos { value } => {
            let Some(value) = value.to_str() else {
                return out;
            };

            let req = CReq::Value { value };
            out.push((req, &triggers.pos));

            if strict_pos {
                return out;
            }
            if value.is_empty() || value == "-" {
                for (name, order) in triggers.args.iter().chain(triggers.flags.iter()) {
                    let req = CReq::Named { name: name.clone() };
                    out.push((req, order));
                }
            } else if value == "--" {
                for (name, order) in triggers.args.iter().chain(triggers.flags.iter()) {
                    if matches!(name, Name::Long(_)) {
                        let req = CReq::Named { name: name.clone() };
                        out.push((req, order));
                    }
                }
            }

            if value.is_empty() || !value.starts_with("-") {
                for (name, order) in triggers.literal.iter() {
                    if name.starts_with(value) {
                        let req = CReq::Literal { name: name.clone() };
                        out.push((req, order));
                    }
                }
            }
        }
    };
    out
}

impl<'p> crate::Executor<'p> {
    pub(crate) fn check_autocomplete(&mut self, arg_os: &'p OsStr) -> Option<Result<(), Error>> {
        // complete should only do anything when requested and we are at the very last item
        let shell = self.ctx.shared.args.complete?;
        if self.ctx.cursor().get() + 1 != self.ctx.shared.args.len() {
            return None;
        }

        let Some(value) = arg_os.to_str() else {
            // Explicitly ignoring non-utf8 items. Produce an empty completion result
            return Some(Err(Error::CompReply(CompReply::default()))); // TODO - this can be const
        };
        let strict_pos = self.ctx.strict_pos.get();
        let arg = if strict_pos {
            Arg::Pos { value: arg_os }
        } else {
            crate::arg::lex_os_arg(arg_os)
        };

        let mut m = BTreeMap::<Id, Vec<CReq<'p>>>::default();
        let local = self.ctx.triggers.borrow();
        let global_triggers = self.ctx.shared.global_triggers.borrow();
        let global = self.full_parser.then_some(&*global_triggers);

        // Normally we traverse each pecking order at once since only sum items can run
        // in parallel, but for autocomplete any item from a prod can run so we'll run
        // orders independent from each other. Global triggers show up alongside local
        // triggers, unlike stage_1 where global takes priority.
        for triggers in std::iter::once(&*local).chain(global) {
            for (req, order) in orders_by_prefix(&arg, triggers, strict_pos) {
                self.mixer.push_peck(order);
                self.to_wake
                    .extend(self.mixer.for_wake(&self.ctx.shared.tasks.borrow()));

                for id in self.to_wake.drain(..) {
                    m.entry(id).or_default().push(req.clone());
                }
            }
        }

        for triggers in std::iter::once(&*local).chain(global) {
            for id in triggers.checks.keys() {
                m.entry(*id).or_default().push(CReq::Value { value });
            }
        }
        drop(local);
        drop(global_triggers);

        // even if there's nothing to return - let's produce an empty set of results so we
        // get a completion instead of the result
        if m.is_empty() {
            // Before returning empty, check if the argument could be a group of short flags
            // like `-aaa` where all chars are valid short flags. If so, emit the group
            // as the completion candidate.
            let reply = if self.full_parser
                && self.is_group_like(arg_os).is_some()
                && let Some(s) = arg_os.to_str()
            {
                CompReply(format!("{s}\n"))
            } else {
                CompReply::default()
            };
            return Some(Err(Error::CompReply(reply)));
        }

        for (id, reason) in m {
            self.ctx
                .shared
                .wakeup_reason
                .replace(Reason::Complete(shell.into(), reason));

            let mut task = self.ctx.task_get(id);
            let done = self.ctx.poll_in_context(&mut task);
            if task.info.parent_id.is_root() {
                continue;
            }
            self.to_propagate.push_back(task.info);
            assert!(done);
        }
        self.kill_in_scope(self.current_scope(), KillReason::NoMatchingInput);
        self.propagate();
        Some(Ok(()))
    }
}

/// Shell completion provider
///
/// `bpaf` uses it with the current input and renders the
/// returned pairs of a completion value and an optional help message.
///
/// Implemented for static slices, vectors and closures. See the
/// [complete](crate::complete) module for the full list.
pub trait Completer<M>: 'static {
    #[doc(hidden)]
    /// Mostly an implementation detail
    fn invoke(&self, ctx: &Ctx, input: &str) -> Vec<(String, Option<String>)>;
}

/// Marker type for completers implemented as a plain closure
///
/// [`Completer<Generic>`] is implemented for
/// `Fn(&str) -> Vec<(String, Option<String>)>`.
///
/// This is an implementation detail to allow to have `Completer` instances
/// for several different closure shapes
pub enum Generic {}
impl<F> Completer<Generic> for F
where
    F: Fn(&str) -> Vec<(String, Option<String>)> + 'static,
{
    fn invoke(&self, _ctx: &Ctx, input: &str) -> Vec<(String, Option<String>)> {
        self(input)
    }
}

impl Completer<()> for &'static [&'static str] {
    fn invoke(&self, _ctx: &Ctx, input: &str) -> Vec<(String, Option<String>)> {
        self.iter()
            .filter(|v| v.starts_with(input))
            .map(|v| (v.to_string(), None))
            .collect()
    }
}

impl Completer<()> for &'static [(&'static str, &'static str)] {
    fn invoke(&self, _ctx: &Ctx, input: &str) -> Vec<(String, Option<String>)> {
        self.iter()
            .filter(|(v, _)| v.starts_with(input))
            .map(|(v, h)| (v.to_string(), Some(h.to_string())))
            .collect()
    }
}

impl Completer<()> for Vec<String> {
    fn invoke(&self, _ctx: &Ctx, input: &str) -> Vec<(String, Option<String>)> {
        self.iter()
            .filter(|v| v.starts_with(input))
            .map(|v| (v.clone(), None))
            .collect()
    }
}

impl Completer<()> for Vec<(String, String)> {
    fn invoke(&self, _ctx: &Ctx, input: &str) -> Vec<(String, Option<String>)> {
        self.iter()
            .filter(|(v, _)| v.starts_with(input))
            .map(|(v, h)| (v.clone(), Some(h.clone())))
            .collect()
    }
}

/// File system completions
///
/// Suggests file and directory names for the current input. Use [`Self::prefix`]
/// and [`Self::suffix`] to filter file names by a mask, directories are always
/// suggested.
///
/// See the [complete][crate::complete] module for usage examples.
#[derive(Default)]
pub struct Fs {
    suffix: Option<&'static str>,
    prefix: Option<&'static str>,
}

impl Fs {
    /// Only suggest files whose name ends with this mask
    ///
    #[doc = example_cd!("complete")]
    pub fn suffix(mut self, mask: &'static str) -> Self {
        self.suffix = Some(mask);
        self
    }

    /// Only suggest files whose name starts with this mask
    ///
    #[doc = example_cd!("complete")]
    pub fn prefix(mut self, mask: &'static str) -> Self {
        self.prefix = Some(mask);
        self
    }
}

impl Completer<()> for Fs {
    fn invoke(&self, ctx: &Ctx, prefix: &str) -> Vec<(String, Option<String>)> {
        if matches!(ctx.shared.args.complete, Some(Shell::Test)) {
            let help = format!("prefix: {:?}, suffix: {:?}", self.prefix, self.suffix);
            return vec![(format!("{prefix:?}"), Some(help))];
        }

        let (dir, file_prefix) = if let Some(pos) = prefix.rfind('/') {
            prefix.split_at(pos + 1)
        } else {
            ("", prefix)
        };

        let dir_path = if dir.is_empty() {
            std::path::Path::new(".")
        } else {
            std::path::Path::new(dir)
        };

        let mut results = Vec::new();
        let Ok(read_dir) = std::fs::read_dir(dir_path) else {
            return results;
        };

        for entry in read_dir.flatten().take(100) {
            let file_name = entry.file_name();
            let file_name = file_name.to_string_lossy();

            if !file_name.starts_with(file_prefix) {
                continue;
            }

            let is_dir = entry.file_type().is_ok_and(|ft| ft.is_dir());

            if is_dir {
                results.push((format!("{dir}{file_name}/"), None));
            } else if self.prefix.is_none_or(|m| file_name.starts_with(m))
                && self.suffix.is_none_or(|m| file_name.ends_with(m))
            {
                results.push((format!("{dir}{file_name}"), None));
            }
        }

        results
    }
}

impl<F> Completer<u8> for F
where
    F: Fn(&mut crate::vault::Storage, &str) -> Vec<(String, Option<String>)> + 'static,
{
    fn invoke(&self, ctx: &Ctx, input: &str) -> Vec<(String, Option<String>)> {
        self(&mut ctx.shared.vault.borrow_mut(), input)
    }
}
