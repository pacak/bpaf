[`Parser::help_callback`] replaces the help entries of the inner parser with text
returned by a callback. The callback receives [`HelpItems`] with the help entries
for the inner parser and returns a `String`.

Use it to filter, reorder or reformat help entries. The callback changes the
`--help` output only and leaves parsing and the usage line unchanged.

The derive API supports `help_callback` annotation both at the top level and at
the individual fields.


[`HelpItems`]: crate::help::custom::HelpItems
