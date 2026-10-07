[`Parser::count`] counts how many times the inner parser succeeds and produces a
`usize`. The parser succeeds with zero when the inner parser doesn't find any
items.

A common use case combines `count` with a required flag such as
[`Named::req_flag`](crate::api::primitives::Named::req_flag) to implement
verbosity levels.

The derive API applies the same repetition with the `count` annotation.
