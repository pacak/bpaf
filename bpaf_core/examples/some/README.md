[`Parser::some`] runs the inner parser one or more times and collects the values
into a [`Vec`]. When the inner parser doesn't find any items, `bpaf` reports the
supplied message as a missing item.

Use [`Parser::many`](crate::Parser::many) to accept zero or more values.

The derive API applies the same repetition with the
`some(MESSAGE)` annotation.
