[`Parser::last`] runs the inner parser repeatedly and keeps only the last value
it finds. When the inner parser doesn't find any items, `bpaf` reports a missing
item.

Unlike [`Parser::many`](crate::Parser::many) the parser can succeed only once
and each new value replaces the previous one.

The derive API applies the same repetition with the `last` annotation.
