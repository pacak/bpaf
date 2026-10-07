[`Parser::custom_usage`] replaces how the parser renders in the "Usage" line of
the `--help` output. The parser still accepts the same items, only the usage text
changes. An empty string removes the parser from the usage line.

The derive API applies the same override with the
`custom_usage(EXPR)` annotation.
