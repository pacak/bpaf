[`Parser::global`] makes the parser's items available in every subcommand.
Global items work both before and after the subcommand name and appear under
"Global options" in the `--help` output, including subcommand help pages.

Without `global`, a parser only matches items at its own command level.
