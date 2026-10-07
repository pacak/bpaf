[`Parser::fallback_str`] uses a string value when the inner parser fails to find
its item. `bpaf` parses the string using the target type's
[`FromStr`](std::str::FromStr) instance, like it does with a value from the
command line.

The fallback doesn't cover errors caused by invalid input. Attach
`display_fallback`, `debug_fallback` or `format_fallback` on the returned parser
to show the fallback in the `--help` output.

This is useful when the fallback value is cheaper to express as a string, for
example a constant from [`env!`](std::env!). For a value of the target type use
[`Parser::fallback`](crate::Parser::fallback).
