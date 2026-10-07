[`Parser::guard`] validates the value produced by the inner parser with a
predicate. When the predicate returns `false`, `bpaf` reports the supplied
message as a parsing error. It does not change the `--help` output.

Use [`Parser::parse`](crate::Parser::parse) when the error message depends on the
value.

The derive API applies the same validation with the
`guard(CHECK, MESSAGE)` annotation.
