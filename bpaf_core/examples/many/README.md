[`Parser::many`] runs the inner parser zero or more times and collects the
values into a [`Vec`]. The parser succeeds with an empty vector when the inner
parser doesn't find its item.

Use [`Parser::some`](crate::Parser::some) to require at least one value,
[`Parser::collect`](crate::Parser::collect) to collect values into any
`FromIterator` type and [`Parser::count`](crate::Parser::count) to count how
many times the inner parser succeeds.

The derive API applies the same repetition with the `many` annotation. `Vec`
fields are repeated by default.
