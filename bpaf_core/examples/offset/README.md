[`Parser::offset`] wraps a primitive parser and returns the parsed value together
with its position in the argument list. The position is `Some(index)` when the
inner parser finds its item and `None` when the item is not found, for example
when a fallback value is used.
