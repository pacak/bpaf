use std::ffi::{OsStr, OsString};

use crate::complete::Shell;

/// Command line inputs for [`OptionParser::run_inner`](crate::OptionParser::run_inner)
///
/// `Args` stores an application name, raw command line items (excluding the
/// program name), and an optional shell completion mode.
/// [`OptionParser::run_inner`](crate::OptionParser::run_inner) accepts any value
/// that implements `Into<Args>` and returns the parsed value or a
/// [`ParseFailure`](crate::api::internal::ParseFailure) without printing or
/// exiting, so it is suitable for tests and manual parsing.
/// [`OptionParser::run`](crate::OptionParser::run) calls `run_inner` with
/// [`std::env::args_os`], prints any failure, and exits the process if can't
/// produce the result.
///
/// The application name appears in help and usage messages and in generated shell
/// completion stubs. Conversions from slices, arrays, and strings use `"app"` as
/// the default name; use [`Args::set_name`] to override the name.
///
/// # Conversions
///
/// - Slices and arrays of `&str` or [`OsString`] become argument items directly.
/// - [`std::env::Args`] and [`std::env::ArgsOs`] take the program name from the
///   first item and use the remaining items as arguments.
/// - `&str` splits a string into shell-like words, which is convenient in tests.
/// - `(&str, &str)` splits the first string into arguments, appends the second
///   string as a single item, and enables [`Shell::Test`] completion mode.
///
/// # Example
///
/// ```
/// use bpaf::api::internal::Args;
/// use bpaf::*;
///
/// let parser = short('f').switch().to_options();
/// let value = parser.run_inner(Args::from("-f")).unwrap();
/// assert!(value);
///
/// // run_inner accepts Into<Args> directly
/// let value = parser.run_inner("-f").unwrap();
/// assert!(value);
///
/// // or a slice if manual splitting is preferred
/// let value = parser.run_inner(&["-f"]).unwrap();
/// assert!(value);
/// ```
#[derive(Debug, Clone)]
pub struct Args {
    pub(crate) app: String,
    pub(crate) items: Vec<OsString>,
    pub(crate) complete: Option<Shell>,
}

impl Args {
    /// Returns the argument item at zero-based index `ix` as an [`OsStr`]
    ///
    /// The application name is not part of the item list.
    pub(crate) fn get(&self, ix: u32) -> Option<&OsStr> {
        Some(self.items.get(ix as usize)?)
    }

    /// Returns the number of command line items excluding the application name
    pub(crate) fn len(&self) -> u32 {
        self.items.len() as u32
    }

    /// Sets the application name used in help, usage, and completion output
    ///
    /// ```
    /// use bpaf::api::internal::Args;
    /// use bpaf::*;
    ///
    /// let parser = short('f').switch().to_options();
    /// let help = parser
    ///     .run_inner(Args::from(&["--help"]).set_name("my_app"))
    ///     .unwrap_err()
    ///     .unwrap_stdout();
    /// assert!(help.contains("my_app"));
    /// ```
    pub fn set_name(mut self, name: impl Into<String>) -> Self {
        self.app = name.into();
        self
    }

    /// Enables shell completion mode for the specified [`Shell`]
    ///
    /// With completion enabled,
    /// [`OptionParser::run_inner`](crate::OptionParser::run_inner) treats the
    /// last argument as a partial token and returns generated completions as a
    /// [`ParseFailure::Console`](crate::api::internal::ParseFailure::Console)
    /// error instead of parsing the input. [`Shell::Test`] produces simple
    /// tab-separated output suitable for tests.
    ///
    /// ```
    /// use bpaf::api::internal::Args;
    /// use bpaf::complete::Shell;
    /// use bpaf::*;
    ///
    /// let parser = long("verbose").switch().to_options();
    /// let args = Args::from("--ver").set_comp(Shell::Test);
    /// let reply = parser.run_inner(args).unwrap_err().unwrap_stdout();
    /// assert!(reply.contains("--verbose"));
    /// ```
    ///
    /// Often it is more convenient to use `From<(&str, &str)>` instance
    ///
    /// ```no_run
    /// use bpaf::*;
    ///
    /// let parser = long("verbose").switch().to_options();
    /// let reply = parser.run_inner(("", "--ver")).unwrap_err().unwrap_stdout();
    /// assert!(reply.contains("--verbose"));
    /// ```
    pub fn set_comp(mut self, shell: Shell) -> Self {
        self.complete = Some(shell);
        self
    }

    /// Replaces a range of raw argument items with new items
    ///
    /// Uses [`Vec::splice`] semantics with indices into the argument list excluding
    /// the application name. Preserves the application name and completion mode.
    /// Useful for expanding aliases or injecting arguments between parse attempts.
    ///
    /// ```
    /// use bpaf::api::internal::Args;
    /// use std::ffi::OsString;
    ///
    /// let mut args = Args::from("--build");
    /// args.splice(
    ///     0..1,
    ///     [OsString::from("--flag"), OsString::from("value")],
    /// );
    /// ```
    pub fn splice(
        &mut self,
        range: impl std::ops::RangeBounds<usize>,
        replace_with: impl IntoIterator<Item = OsString>,
    ) {
        self.items.splice(range, replace_with);
    }
}

impl Args {
    /// Creates `Args` from an application name and command line items
    ///
    /// `app` appears in help, usage, and completion output. `items` excludes the
    /// program name and accepts anything convertible into [`OsString`].
    /// Completion mode starts disabled.
    ///
    /// Panics if `items` contains `i32::MAX` or more elements.
    ///
    /// ```no_run
    /// use bpaf::api::internal::Args;
    ///
    /// let args = Args::make("my_app", ["--verbose", "file.txt"]);
    /// ```
    pub fn make(
        app: impl Into<String>,
        items: impl IntoIterator<Item = impl Into<OsString>>,
    ) -> Self {
        let items: Vec<OsString> = items.into_iter().map(|v| v.into()).collect();
        assert!(
            items.len() < i32::MAX as usize,
            "Way too many command line arguments"
        );
        Self {
            app: app.into(),
            complete: None,
            items,
        }
    }
}

/// Returns an argument item by zero-based index
///
/// Panics if `index` is out of bounds. The application name is not part of the
/// item list.
impl std::ops::Index<u32> for Args {
    type Output = OsString;

    fn index(&self, index: u32) -> &Self::Output {
        &self.items[index as usize]
    }
}

/// Creates `Args` from a slice of string arguments
///
/// Uses `"app"` as the application name and leaves completion mode disabled.
impl From<&[&str]> for Args {
    fn from(value: &[&str]) -> Self {
        Self::make("app", value.iter().map(OsString::from))
    }
}

/// Creates `Args` from a slice of OS string arguments
///
/// Uses `"app"` as the application name and leaves completion mode disabled.
impl From<&[OsString]> for Args {
    fn from(value: &[OsString]) -> Self {
        Self::make("app", value.iter().cloned())
    }
}

/// Creates `Args` from a fixed-size array of string arguments
///
/// Uses `"app"` as the application name and leaves completion mode disabled.
impl<const W: usize> From<&[&str; W]> for Args {
    fn from(value: &[&str; W]) -> Self {
        Self::make("app", value.iter().map(OsString::from))
    }
}

/// Creates `Args` from an owned fixed-size array of string arguments
///
/// Uses `"app"` as the application name and leaves completion mode disabled.
impl<const W: usize> From<[&str; W]> for Args {
    fn from(value: [&str; W]) -> Self {
        Self::make("app", value.iter().map(OsString::from))
    }
}

/// Creates `Args` from process argumeVnts
///
/// It is almost always better to use conversion from [`ArgsOs`](std::env::ArgsOs)
impl From<std::env::Args> for Args {
    fn from(mut value: std::env::Args) -> Self {
        let app = std::path::Path::new(&value.next().expect("Empty args?"))
            .file_name()
            .expect("No file?")
            .to_string_lossy()
            .into_owned();
        Self::make(app, value.map(OsString::from))
    }
}

/// Creates `Args` from OS process arguments
impl From<std::env::ArgsOs> for Args {
    fn from(mut value: std::env::ArgsOs) -> Self {
        let app = std::path::Path::new(&value.next().expect("Empty args?"))
            .file_name()
            .expect("No file?")
            .to_string_lossy()
            .into_owned();
        Self::make(app, value)
    }
}

/// Creates `Args` by splitting a command line string into shell-like words
///
/// Splits on whitespace, handles single and double quotes, backslash escapes, and
/// `#` comments, and uses `"app"` as the application name with completion mode
/// disabled. Panics if a quote is left unclosed. Useful for tests with
/// [`OptionParser::run_inner`](crate::OptionParser::run_inner).
///
/// ```
/// use bpaf::api::internal::Args;
/// use bpaf::*;
///
/// let parser = long("output").argument::<String>("FILE").to_options();
/// let args = Args::from("--output 'my file.txt'");
/// assert_eq!(parser.run_inner(args).unwrap(), "my file.txt");
/// ```
impl From<&str> for Args {
    fn from(value: &str) -> Self {
        Self::make("app", split(value).unwrap().into_iter().map(OsString::from))
    }
}

/// Creates `Args` from shell-like arguments and a trailing completion fragment
///
/// Splits the first component into shell-like words, appends the second component
/// as a single unsplit item, and enables [`Shell::Test`] completion mode. Useful
/// for testing shell completion without invoking a real shell. Panics if the first
/// component contains an unclosed quote.
///
/// ```no_run
/// use bpaf::api::internal::Args;
/// use bpaf::*;
///
/// let parser = long("verbose").switch().to_options();
/// let args = Args::from(("", "--ver"));
/// let reply = parser.run_inner(args).unwrap_err().unwrap_stdout();
/// assert!(reply.contains("--verbose"));
/// ```
impl From<(&str, &str)> for Args {
    fn from(value: (&str, &str)) -> Self {
        let mut items = split(value.0)
            .unwrap()
            .into_iter()
            .map(OsString::from)
            .collect::<Vec<_>>();
        items.push(OsString::from(value.1));
        let mut res = Self::make("app", items);
        res.complete = Some(Shell::Test);
        res
    }
}

/// An error returned when shell parsing fails.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParseError;

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("missing closing quote")
    }
}

impl std::error::Error for ParseError {}

enum State {
    /// Within a delimiter.
    Delimiter,
    /// After backslash, but before starting word.
    Backslash,
    /// Within an unquoted word.
    Unquoted,
    /// After backslash in an unquoted word.
    UnquotedBackslash,
    /// Within a single quoted word.
    SingleQuoted,
    /// Within a double quoted word.
    DoubleQuoted,
    /// After backslash inside a double quoted word.
    DoubleQuotedBackslash,
    /// Inside a comment.
    Comment,
}

fn split(s: &str) -> Result<Vec<String>, ParseError> {
    use State::*;

    let mut words = Vec::new();
    let mut word = String::new();
    let mut chars = s.chars();
    let mut state = Delimiter;

    loop {
        state = if let Some(c) = chars.next() {
            // Process new character
            match state {
                Delimiter => match c {
                    '\'' => SingleQuoted,
                    '\"' => DoubleQuoted,
                    '\\' => Backslash,
                    '\t' | ' ' | '\n' => Delimiter,
                    '#' => Comment,
                    c => {
                        word.push(c);
                        Unquoted
                    }
                },
                Backslash => match c {
                    '\n' => Delimiter,
                    c => {
                        word.push(c);
                        Unquoted
                    }
                },
                Unquoted => match c {
                    '\'' => SingleQuoted,
                    '\"' => DoubleQuoted,
                    '\\' => UnquotedBackslash,
                    '\t' | ' ' | '\n' => {
                        words.push(std::mem::take(&mut word));
                        Delimiter
                    }
                    c => {
                        word.push(c);
                        Unquoted
                    }
                },
                UnquotedBackslash => match c {
                    '\n' => Unquoted,
                    c => {
                        word.push(c);
                        Unquoted
                    }
                },
                SingleQuoted => match c {
                    '\'' => Unquoted,
                    c => {
                        word.push(c);
                        SingleQuoted
                    }
                },
                DoubleQuoted => match c {
                    '\"' => Unquoted,
                    '\\' => DoubleQuotedBackslash,
                    c => {
                        word.push(c);
                        DoubleQuoted
                    }
                },
                DoubleQuotedBackslash => match c {
                    '\n' => DoubleQuoted,
                    '$' | '`' | '"' | '\\' => {
                        word.push(c);
                        DoubleQuoted
                    }
                    c => {
                        word.push('\\');
                        word.push(c);
                        DoubleQuoted
                    }
                },
                Comment => match c {
                    '\n' => Delimiter,
                    _ => Comment,
                },
            }
        } else {
            // Process end of input
            match state {
                Delimiter | Comment => break,
                Backslash => {
                    word.push('\\');
                    words.push(std::mem::take(&mut word));
                    break;
                }
                Unquoted => {
                    words.push(std::mem::take(&mut word));
                    break;
                }
                UnquotedBackslash => {
                    word.push('\\');
                    words.push(std::mem::take(&mut word));
                    break;
                }
                SingleQuoted | DoubleQuoted | DoubleQuotedBackslash => return Err(ParseError),
            }
        }
    }

    Ok(words)
}
