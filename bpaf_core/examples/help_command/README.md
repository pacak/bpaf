[`help::command`] adds a `help` subcommand that prints the help page for a
command. Combine it with the command parsers using [`or_else`] or [`construct!`]
and match the output type of the other commands.

The `help` subcommand never produces a value: it renders the help page for the
requested subcommand or reports an unrecognized command name. Running `app help`
without arguments prints the top-level help page, and `app help add` prints the
help page for `add`.

The derive API has no dedicated help command annotation. Use the `or_else`
annotation on the command enum with [`help::command`] as its argument.

[`help::command`]: crate::help::command
[`or_else`]: Parser::or_else
[`construct!`]: crate::construct
