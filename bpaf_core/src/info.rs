//! All the customization is done though custom/info

use crate::{
    Exit, OptionParser, Parser, console_writer::Colorscheme, help, macros::example_cd,
    traits::BoxParser,
};

/// Information about the option parser, exposed via [`Visitor`](crate::traits::Visitor)
///
/// This struct gives information about the parser, but doesn't let to set anything.
#[non_exhaustive]
pub struct Info {
    /// Custom header, if any
    pub header: Option<&'static str>,

    /// Custom description, if any
    pub descr: Option<&'static str>,

    /// Custom footer, if any
    pub footer: Option<&'static str>,

    /// Custom usage line, if any
    pub usage: Option<&'static str>,

    /// Should parser print usage line if fails with no input?
    pub fallback_to_usage: bool,

    /// Custom parser for help flags
    pub help: Option<BoxParser<help::Help>>,

    /// Colorscheme to use for rendering help and error messages
    pub colorscheme: &'static Colorscheme,

    /// Width to format help output and error message
    pub max_width: usize,
}

impl Default for Info {
    fn default() -> Self {
        Self {
            header: Default::default(),
            descr: Default::default(),
            footer: Default::default(),
            usage: Default::default(),
            fallback_to_usage: false,
            help: None,
            colorscheme: &Colorscheme::BRIGHT,
            max_width: crate::console_writer::MAX_WIDTH,
        }
    }
}

impl Info {
    pub(crate) fn help_parser<'a>(
        &'a self,
        place: &'a mut Option<BoxParser<help::Help>>,
    ) -> &'a BoxParser<help::Help> {
        self.help.as_ref().unwrap_or_else(|| {
            place.insert(
                help::once_twice()
                    .then_exit(Exit::current_parser)
                    .into_box(),
            )
        })
    }
}

impl<T> OptionParser<T> {
    /// Override the parser `bpaf` uses to decide when and how to render the `--help`
    ///
    /// Parser must consume at least one item, use
    /// [`Named::req_flag`](crate::api::primitives::Named::req_flag) or similar
    ///
    #[doc = example_cd!("help_parser")]
    ///
    #[doc = example_cd!("help_parser_advanced")]
    pub fn help_parser(mut self, parser: impl Parser<Output = help::Help> + 'static) -> Self {
        self.info.help = Some(parser.then_exit(Exit::current_parser).into_box());
        self
    }

    /// Set the color scheme used by the help and error messages
    ///
    /// `bpaf` applies colors only when it writes to a terminal. Use
    /// [`Colorscheme::DULL`] or [`Colorscheme::BRIGHT`] for the built-in
    /// schemes or create a custom [`Colorscheme`].
    ///
    #[doc = example_cd!("colorscheme")]
    pub fn colorscheme(mut self, colorscheme: &'static Colorscheme) -> Self {
        self.info.colorscheme = colorscheme;
        self
    }

    /// Set the maximum width of the generated help and error messages
    ///
    /// By default `bpaf` uses the terminal width.
    ///
    #[doc = example_cd!("max_width")]
    pub fn max_width(mut self, width: usize) -> Self {
        self.info.max_width = width;
        self
    }
}
