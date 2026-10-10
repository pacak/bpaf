[`Named::req_flag`] creates a flag with no absent value. The parser succeeds
with the present value only when the named item is present on the command line
or the environment variable is set, and fails otherwise.

`req_flag` maps naturally to enum unit variants: each variant becomes a flag in
a [sum](crate::api::algebra) and `bpaf` requires at least one such parser
to succeed unless a [`fallback`](Parser::fallback) is attached or one
of the parsers is marked with [`Flag::default`].

For a value with a default, use [`Named::flag`] or [`Named::switch`].
