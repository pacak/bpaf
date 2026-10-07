[`Parser::optional`] makes the value optional. The parser produces `Some` when
the inner parser finds its item and `None` when the item is absent.

The `--help` output encases optional items in `[]`. Errors caused by invalid
input still pass through, only a missing item turns into `None`.

The derive API applies the same option with the `optional` annotation. `Option`
fields are optional by default.
