[`Parser::map`] applies a pure function to the value produced by the inner
parser. It does not change the parsing behavior or the `--help` output.

The function can't fail. Use [`Parser::parse`](crate::Parser::parse) for a
fallible transformation and [`Parser::guard`](crate::Parser::guard) for
validation.

The derive API applies the same transformation with the
`map(EXPR)` annotation.
