[`Named::argument`] parses an option-argument: a named item that takes a value.
The value can follow the name as a separate item, be attached with `=`, or, for
a short name, be attached directly to the name.

`argument` parses the value using the target type's [`FromStr`] instance. When
the compiler can't infer the target type, specify it with a turbofish.

If the named item is not present on the command line, `bpaf` tries the
environment variables registered with [`Named::env`].

[`Named::argument`] returns an [`Argument`] parser with one inherent method:
- [`Self::help()`](Argument::help) adds a help message for use in `--help` output.

Add names with [`Named::short`] and [`Named::long`] and environment variables
with [`Named::env`] before calling [`Named::argument`].

Multiple parsers can share the same names. `bpaf` picks the parser that
consumes the most input, see [precedence](crate::api::precedence).
