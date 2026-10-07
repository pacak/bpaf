[`OptionParser::usage`] replaces the generated usage line with the supplied
text.

[`OptionParser::fallback_to_usage`] prints the help message when the parser
finds no arguments at all and fails with a missing item, instead of reporting
the missing item.

The derive API applies both with the `usage(TEXT)` and `fallback_to_usage`
annotations.
