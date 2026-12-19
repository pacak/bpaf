[`Parser::then_exit`] runs a closure when the inner parser succeeds and turns
the result into an [`Exit`]. Use [`Exit::success`] to print a message to
`stdout` and exit with code 0, [`Exit::failure`] to print an error to `stderr`
and exit with code 1, or [`Exit::current_parser`] to stop the current parser
and return a value without exiting. Parsing failures pass through unchanged.

Combine it with [`Parser::or_else`] to add a flag such as a custom `--version`
that prints a message and exits.
