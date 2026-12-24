use crate::macros::marker_codes;

pub(crate) const MAX_WIDTH: usize = 100;
pub(crate) const MAX_TAB: usize = 28;

/// Rendered text with layout metadata used to produce final help or error output
///
/// `bpaf` returns `Styled` from [`OptionParser::run_inner`](crate::OptionParser::run_inner)
/// method if parsing didn't produce the result. Convert it to a `String` that can be reported
/// to a user with [`Self::mono`] or [`Self::apply`].
///
#[derive(Debug, Clone)]
pub struct Styled {
    pub(crate) raw: String,
    pub(crate) tab: usize,
}

impl From<&str> for Styled {
    fn from(value: &str) -> Self {
        Self {
            raw: value.to_string(),
            tab: 0,
        }
    }
}

impl From<String> for Styled {
    fn from(raw: String) -> Self {
        Self { raw, tab: 0 }
    }
}

impl Styled {
    /// Render the text without colors, wrapping lines to `max_width`
    #[inline]
    pub fn mono(&self, max_width: usize) -> String {
        apply_style(&self.raw, self.tab, None, max_width)
    }

    /// Render the text with a colorscheme, wrapping lines to `max_width`
    #[inline]
    pub fn apply(&self, scheme: &Colorscheme, max_width: usize) -> String {
        apply_style(&self.raw, self.tab, Some(scheme), max_width)
    }

    pub(crate) fn with_cs(&self, colorscheme: Option<&Colorscheme>, max_width: usize) -> String {
        if let Some(cs) = colorscheme {
            self.apply(cs, max_width)
        } else {
            self.mono(max_width)
        }
    }
}

/// Apply color scheme, split long lines and layout tab column
/// - lines must have at most one tab
/// - lines that start with 2 or more spaces are not wrapped
/// - all line breaks are preserved
#[inline(never)]
fn apply_style(input: &str, tab: usize, scheme: Option<&Colorscheme>, max_width: usize) -> String {
    let mut out = String::new();
    for line in input.lines() {
        let mut cursor = 0;
        match line.split_once('\t') {
            Some((key, help)) => {
                // don't insert linebreaks into "key" section of the help message
                write_styled(0, usize::MAX, key, scheme, &mut cursor, &mut out, false);
                if cursor > tab && !help.is_empty() {
                    out.push_str("  ");
                }
                for (ix, word) in help.split_ascii_whitespace().enumerate() {
                    write_styled(tab, max_width, word, scheme, &mut cursor, &mut out, ix > 0);
                }
            }

            None => {
                // don't insert extra linebreaks for lines that start with two spaces
                if line.starts_with("  ") {
                    write_styled(0, usize::MAX, line, scheme, &mut cursor, &mut out, false);
                } else {
                    for (ix, word) in line.split_ascii_whitespace().enumerate() {
                        write_styled(0, max_width, word, scheme, &mut cursor, &mut out, ix > 0);
                    }
                }
            }
        }
        out.push('\n');
    }
    out
}

/// Apply final style to the rendering, input MUST NOT contain ANSI sequences
fn write_styled(
    start: usize,
    end: usize,
    from: &str,
    scheme: Option<&Colorscheme>,
    cursor: &mut usize,
    output: &mut String,
    pending_sep: bool,
) {
    use crate::miniansi::Frag;

    if let Some(missing) = start.checked_sub(*cursor) {
        output.extend(std::iter::repeat_n(' ', missing));
        *cursor = start;
    }

    let word_width: usize = crate::miniansi::split(from)
        .map(|f| match f {
            Frag::Str(s) => char_width(s),
            Frag::Code(Style::MonoTick) if scheme.is_none() => 1,
            Frag::Code(_) => 0,
        })
        .sum();

    let sep = pending_sep as usize;
    if *cursor + sep + word_width > end {
        output.push('\n');
        *cursor = start;
        if start > 0 {
            output.extend(std::iter::repeat_n(' ', start));
        }
    } else if pending_sep {
        output.push(' ');
        *cursor += 1;
    }

    for item in crate::miniansi::split::<Style>(from) {
        match item {
            Frag::Str(s) => {
                output.push_str(s);
                *cursor += char_width(s);
            }

            Frag::Code(code) => {
                if let Some(scheme) = scheme {
                    output.push_str(scheme[code]);
                } else if code == Style::MonoTick {
                    output.push('\'');
                }
            }
        }
    }
}

/// Colors used by the help and error messages
///
/// Each field contains an
/// [ANSI escape sequence](https://en.wikipedia.org/wiki/ANSI_escape_code#Select_Graphic_Rendition_parameters)
/// for the corresponding [`Style`].
/// Use [`Self::DULL`] or [`Self::BRIGHT`] for the built-in schemes or define a
/// custom scheme for [`OptionParser::colorscheme`](crate::OptionParser::colorscheme).
///
/// # Example
///
/// ```no_run
/// use bpaf::help::Colorscheme;
/// use bpaf::*;
///
/// const CUSTOM: Colorscheme = Colorscheme {
///     text: "\x1b[0m",
///     emphasis: "\x1b[1m",
///     literal: "\x1b[1;32m",
///     metavar: "\x1b[1;34m",
///     header: "\x1b[1;36m",
///     valid: "\x1b[1;32m",
///     invalid: "\x1b[1;31m",
/// };
/// # fn w() {
/// let parser = short('a').switch().to_options().colorscheme(&CUSTOM);
/// let opts = parser.run();
/// // ...
/// # }
/// ```
///
#[derive(Copy, Clone)]
pub struct Colorscheme {
    /// Plain text and resetting style
    pub text: &'static str,

    /// Emphasized words such as headings and usage labels
    pub emphasis: &'static str,

    /// Literal user input such as flag names
    pub literal: &'static str,

    /// Value placeholders (metavars)
    pub metavar: &'static str,

    /// Section headers
    pub header: &'static str,

    /// Valid input in error messages
    pub valid: &'static str,

    /// Invalid input in error messages
    pub invalid: &'static str,
    // TODO - custom1, custom2?
}

impl std::ops::Index<Style> for Colorscheme {
    type Output = &'static str;

    fn index(&self, index: Style) -> &Self::Output {
        match index {
            Style::Text => &self.text,
            Style::Emphasis => &self.emphasis,
            Style::Literal => &self.literal,
            Style::Metavar => &self.metavar,
            Style::Header => &self.header,
            Style::Valid => &self.valid,
            Style::Invalid => &self.invalid,
            Style::MonoTick => &"",
        }
    }
}
impl std::fmt::Debug for Colorscheme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Colorscheme {..}").finish()
    }
}

impl Colorscheme {
    /// Underline and bold decorations without colors
    ///
    /// Suitable for terminals that don't support or display colors reliably.
    pub const DULL: Self = Self {
        emphasis: "\x1b[4m\x1b[1m", // underline + bold
        literal: "\x1b[4m",         // underline
        metavar: "\x1b[1m",         // bold
        header: "\x1b[4m\x1b[1m",   // underline + bold
        invalid: "\x1b[31m",        // red
        valid: "\x1b[32m",          // green
        text: "\x1b[0m",            // reset
    };
    /// Bright colors for emphasis, literals, metavars, and headers
    ///
    /// Uses standard red and green for invalid and valid input.
    pub const BRIGHT: Self = Self {
        emphasis: "\x1b[1m\x1b[33m", // bold yellow
        literal: "\x1b[1m\x1b[32m",  // bold green
        metavar: "\x1b[1m\x1b[34m",  // bold blue
        header: "\x1b[1m\x1b[36m",   // bold cyan
        invalid: "\x1b[31m",         // red
        valid: "\x1b[32m",           // green
        text: "\x1b[0m",             // reset
    };
}

/// Semantic category of rendered help or error output
///
/// Each fragment of help or error output is tagged with a `Style`. Renderers map
/// the style to an ANSI sequence using [`Colorscheme`] or strip styling in
/// monochrome mode.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Style {
    /// Plain text without decorations
    ///
    /// Used as the base style and to reset formatting.
    Text,

    /// Emphasized words such as help headings and labels
    ///
    /// Used for things like "Usage" and "Available options".
    Emphasis,

    /// Literal tokens the user should type
    ///
    /// Used for flag, command, and literal argument names.
    Literal,

    /// Placeholder for a value supplied by the user
    ///
    /// Used for metavars such as `FILE` or `ARG`.
    Metavar,

    /// Section header
    ///
    /// Used for headings such as custom help sections.
    Header,

    /// Valid user input
    ///
    /// Used in error messages to highlight accepted values and flags.
    Valid,

    /// Invalid user input
    ///
    /// Used in error messages to highlight rejected or unknown values.
    Invalid,

    /// Quote marker inserted only in monochrome output
    ///
    /// Rendered as a single quote in monochrome output and hidden
    /// when colors are enabled.
    MonoTick,
}

marker_codes! {
    Style;

    /// Marker for plain text and resetting style
    pub const TEXT = 0 => Style::Text;
    /// Marker for emphasized words such as help headings and labels
    pub const EMPHASIS = 1 => Style::Emphasis;
    /// Marker for literal tokens the user should type
    pub const LITERAL = 2 => Style::Literal;
    /// Marker for value placeholders such as `FILE` or `ARG`
    pub const METAVAR = 3 => Style::Metavar;
    /// Marker for section headers
    pub const HEADER = 4 => Style::Header;
    /// Marker for valid user input
    pub const VALID = 5 => Style::Valid;
    /// Marker for invalid user input
    pub const INVALID = 6 => Style::Invalid;
    /// Marker for the quote inserted only in monochrome output
    pub(crate) const MONO_TICK = 7 => Style::MonoTick;
}

#[inline(never)]
pub(crate) fn char_width(s: &str) -> usize {
    s.chars().count()
}

#[cfg(test)]
mod tests {
    use super::{
        Colorscheme, EMPHASIS, HEADER, INVALID, LITERAL, MAX_WIDTH, METAVAR, MONO_TICK, Style,
        TEXT, VALID, apply_style,
    };
    use crate::miniansi::{Frag, split};

    #[test]
    fn render_simple() {
        let r = apply_style("a\tb", 10, None, MAX_WIDTH);
        assert_eq!(r, "a         b\n");

        let r = apply_style("a\n\tb", 6, None, MAX_WIDTH);
        assert_eq!(r, "a\n      b\n");

        let r = apply_style("a b c d", 3, None, MAX_WIDTH);
        assert_eq!(r, "a b c d\n");
    }

    #[test]
    fn code_stays_with_adjacent_word_on_wrap() {
        let long_a = "a".repeat(120);
        let input = format!("foo {EMPHASIS}{long_a}{TEXT}");
        let r = apply_style(&input, 0, Some(&Colorscheme::DULL), MAX_WIDTH);

        let mut lines = r.lines();
        let first = lines.next().unwrap();
        let second = lines.next().unwrap();
        assert_eq!(lines.next(), None);

        assert_eq!(first, "foo");
        assert!(!first.contains(Colorscheme::DULL[Style::Emphasis]));

        let em = Colorscheme::DULL[Style::Emphasis];
        let reset = Colorscheme::DULL[Style::Text];
        assert!(second.starts_with(em));
        assert!(second.ends_with(&format!("{long_a}{reset}")));
    }

    #[test]
    fn style_codes_roundtrip() {
        let cases = [
            (TEXT, 0, Style::Text),
            (EMPHASIS, 1, Style::Emphasis),
            (LITERAL, 2, Style::Literal),
            (METAVAR, 3, Style::Metavar),
            (HEADER, 4, Style::Header),
            (VALID, 5, Style::Valid),
            (INVALID, 6, Style::Invalid),
            (MONO_TICK, 7, Style::MonoTick),
        ];
        for (marker, code, style) in cases {
            assert_eq!(marker, format!("\u{1B}[{code}m"));
            assert_eq!(Style::try_from(code), Ok(style));
            assert_eq!(split::<Style>(marker).next(), Some(Frag::Code(style)));
        }
        assert_eq!(Style::try_from(cases.len() as u32), Err(()));
    }

    #[test]
    fn code_stays_with_word_when_word_fits() {
        let input = format!("{EMPHASIS}foo{TEXT}");
        let r = apply_style(&input, 0, Some(&Colorscheme::DULL), MAX_WIDTH);

        let expected = format!(
            "{E}foo{T}\n",
            E = Colorscheme::DULL[Style::Emphasis],
            T = Colorscheme::DULL[Style::Text],
        );
        assert_eq!(r, expected);
    }
}
