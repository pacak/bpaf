[`Parser::help_literal`] replaces how the inner parser renders in the `--help`
output with a static string. Parsing and the usage line stay unchanged.

Use it to customize the help entry for a single option or argument, for
example to show all aliases or use a custom layout.
