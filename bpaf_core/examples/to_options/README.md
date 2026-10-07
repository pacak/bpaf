[`Parser::to_options`] converts a composed parser into an [`OptionParser`].

`OptionParser` is the top level parser. In addition to parsing the arguments it
handles `--help` and `--version`, prints errors and picks the exit code. It
implements [`Parser`] and exposes methods to customize the generated help
output.

The derive API generates an `OptionParser` directly with the
[`options`](crate::derive_docs) mode.
