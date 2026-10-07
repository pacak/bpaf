[`Parser::fallback_with`] calls a closure to produce a value when the inner
parser fails to find its item. The closure returns a `Result`, so the fallback
can fail: `bpaf` reports an error from the closure as a parsing error.

The fallback covers a missing item, but not errors caused by invalid input. The
closure runs only when the value is needed. For a fixed value use
[`Parser::fallback`](crate::Parser::fallback).

The derive API applies the same fallback with the
`fallback_with(EXPR)` annotation.
