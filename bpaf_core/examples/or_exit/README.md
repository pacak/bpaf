[`Parser::or_exit`] replaces a parsing failure of the inner parser with a custom
[`Exit`]. The closure receives a [`ParseFailure`] and returns [`Exit::failure`]
for an error message on `stderr` or [`Exit::success`] for a message on `stdout`.
Successful parsing and the `--help` output stay unchanged.

The derive API applies the same handler with the `or_exit(EXPR)` annotation.
