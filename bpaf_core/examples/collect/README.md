[`Parser::collect`] runs the inner parser repeatedly and collects the values
into any type that implements [`FromIterator`]. Use it to collect values into a
set, a map or another container instead of a `Vec`.

Use [`Parser::many`](crate::Parser::many) to collect values into a `Vec` and
[`Parser::count`](crate::Parser::count) to count the successes.

The derive API applies the same repetition with the `collect` annotation.
