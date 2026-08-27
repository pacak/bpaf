[`Parser::into_rc`] converts a parser into a cloneable [`RcParser`] with the same
output. Clone the parser to reuse the same definition in multiple places.

`into_rc` is not supported with derive API directly due to generated type signatures,
but since derived parsers still implement `Parser` trait - it is possible to convert
then into cloneable version for use in combinatoric context.
