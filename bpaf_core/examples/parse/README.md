[`Parser::parse`] applies a fallible transformation to the value produced by the
inner parser. It does not change the parsing behavior or the `--help` output.

The function returns a `Result`. When it returns an error, `bpaf` reports the
error string as a parsing error. Use [`Parser::map`](crate::Parser::map) for an
infallible transformation.

The derive API applies the same transformation with the
`parse(EXPR)` annotation.
