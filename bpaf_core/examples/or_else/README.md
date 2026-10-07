[`Parser::or_else`] combines two parsers that produce the same type into
alternatives. `bpaf` tries both parsers: when both succeed, the parser that
consumes more input wins. If both consume the same amount, the leftmost parser
wins.

Chain several `or_else` calls for more alternatives, or use
[`construct!`](crate::construct) with a bracketed list:
`construct!([a, b, c])`. The derive API applies the same combination to enum
variants.
