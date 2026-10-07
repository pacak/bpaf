[`OptionParser::colorscheme`](crate::OptionParser::colorscheme) sets the colors
used for the help and error messages. `bpaf` applies colors only when it writes
to a terminal.

Use the built-in
[`Colorscheme::DULL`](crate::help::Colorscheme::DULL) or
[`Colorscheme::BRIGHT`](crate::help::Colorscheme::BRIGHT) schemes, or build a
custom [`Colorscheme`](crate::help::Colorscheme) by supplying an ANSI escape
sequence for each [`Style`](crate::help::Style). The example defines a custom
scheme.

The derive API applies the same scheme with the `colorscheme(EXPR)` annotation.
