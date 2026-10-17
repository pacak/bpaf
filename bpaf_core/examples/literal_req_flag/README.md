[`Literal::req_flag`] creates a flag with no absent value. The parser succeeds
with the present value only when the literal is on the command line, and fails
otherwise.

`req_flag` maps naturally to enum unit variants: each variant becomes a literal
in a [sum](crate::api::algebra), and `bpaf` requires at least one variant to
succeed unless the parser has a [fallback](Parser::fallback) or accepts
absence, for example with [`optional`](Parser::optional).

For a value with a default, use [`Literal::flag`] or [`Literal::switch`].
