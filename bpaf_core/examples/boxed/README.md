[`Parser::into_box`] converts a parser into a [`BoxParser`] with the same
output. Boxing erases the concrete parser type, so branches that produce the
same output but have different parser types can be selected at runtime:
`if condition { a.into_box() } else { b.into_box() }`.

Boxing also reduces the size of deeply nested parser types at the cost of an
indirection.

The derive API applies the same boxing with the `boxed` annotation.
