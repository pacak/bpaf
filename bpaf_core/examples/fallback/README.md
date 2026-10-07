[`Parser::fallback`] uses a fixed value when the inner parser fails to find its
item. The fallback doesn't cover errors caused by invalid input.

Methods on the returned parser control how the fallback value shows up in the
`--help` output:

- `display_fallback` uses the [`Display`](std::fmt::Display) representation.
- `debug_fallback` uses the [`Debug`](std::fmt::Debug) representation.
- `format_fallback` uses a custom formatting function.

Use [`Parser::fallback_str`](crate::Parser::fallback_str) to parse the fallback
with [`FromStr`](std::str::FromStr), and
[`Parser::fallback_with`](crate::Parser::fallback_with) for a fallback that can
fail.
