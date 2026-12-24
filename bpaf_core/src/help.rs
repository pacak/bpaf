//! Customizations for `--help` output and help/errors colorscheme
//!
//! `bpaf` uses doc comments on fields and strings passed to `help` methods (such
//! as [`Named::help`](crate::api::primitives::Named::help) in the help output by
//! following those rules:
//!
//! 1. Everything up to the first blank line is included into a "short" help message
//! 2. Everything is included into a "long" help message
//! 3. `bpaf` preserves linebreaks followed by a line that starts with a space:
//!    ```text
//!    this linebreak ->
//!    is removed
//!
//!    but this one ->
//!     is preserved
//!
//!    ^ note the whitespace!
//!    ```
//! 4. Linebreaks are removed otherwise

use crate::{BoxParser, Parser, long, macros::example_cd, short};
pub use crate::{
    console_writer::{Colorscheme, Style},
    help_cmd::help_command as command,
};

pub mod custom {
    //! Types for customizing the `--help` output with callbacks and literal text
    //!
    //! Use [`Parser::help_callback`](crate::Parser::help_callback) to receive
    //! [`HelpItems`] for a parser and render a replacement help message, or
    //! [`Parser::help_literal`](crate::Parser::help_literal) to provide a static
    //! replacement string. The block marker constants in this module can be used
    //! to direct custom help text to a specific output section.
    pub use crate::custom_help::*;
}

pub mod style {
    //! Marker snippets for styling help and error text
    //!
    //! These ANSI escape code-like sequences are used by bpaf for internal
    //! representation at runtime and will be mapped to the final color with the
    //! corresponding [`Colorscheme`](crate::help::Colorscheme) entry or stripped
    //! in monochrome mode. They are not final terminal colors.
    //!
    //! Codes are stable, so it is safe to use the string values in help messages
    //! or [`Parser::help_literal`](crate::Parser::help_literal) strings.
    //!
    //! # Example
    //!
    //! ```
    //! use bpaf::help::style::{EMPHASIS, TEXT};
    //!
    //! assert_eq!(EMPHASIS, "\u{1B}[1m");
    //! assert_eq!(TEXT, "\u{1B}[0m");
    //! ```
    pub use crate::console_writer::{EMPHASIS, HEADER, INVALID, LITERAL, METAVAR, TEXT, VALID};
}

/// How much of the help to print
///
/// Make a parser that produces this type and use it with
/// [`OptionParser::help_parser`](crate::OptionParser::help_parser) produce this type:
/// - [`Help::Brief`] prints the short version of the help.
/// - [`Help::Full`] prints the full version with long descriptions.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Default)]
pub enum Help {
    /// Print the short version of the help
    #[default]
    Brief,
    /// Print the full version of the help, including long descriptions
    Full,
}

/// Pass `-h` for short and `--help` for long help version
///
#[doc = example_cd!("help_parser")]
pub fn short_long() -> BoxParser<Help> {
    let h = short('h').req_flag(Help::Brief);
    let hh = long("help").req_flag(Help::Full);
    h.or_else(hh)
        .help_literal("    \u{1B}[2m-h\u{1B}[0m, \u{1B}[2m--help\u{1B}[0m\tPrints help information")
        .hide_usage()
        .into_box()
}

/// Pass `-h` / `--help` once for short and twice - for long version
///
/// **This is what `bpaf` uses by default. It is provided primarily for completeness.**
///
#[doc = example_cd!("help_parser")]
pub fn once_twice() -> BoxParser<Help> {
    short('h')
        .long("help")
        .help("Prints help information")
        .req_flag(())
        .count()
        .parse(|c| match c {
            1 => Ok(Help::Brief),
            2 => Ok(Help::Full),
            _ => Err("not help"),
        })
        .hide_usage()
        .into_box()
}

/// Both `-h` and `--help` print long version
///
#[doc = example_cd!("help_parser")]
pub fn always_full() -> BoxParser<Help> {
    short('h')
        .long("help")
        .help("Prints help information")
        .req_flag(Help::Full)
        .hide_usage()
        .into_box()
}

/// Both `-h` and `--help` print short version
///
#[doc = example_cd!("help_parser")]
pub fn always_brief() -> BoxParser<Help> {
    short('h')
        .long("help")
        .help("Prints help information")
        .req_flag(Help::Brief)
        .hide_usage()
        .into_box()
}
