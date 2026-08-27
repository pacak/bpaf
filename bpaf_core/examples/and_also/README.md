[`Parser::and_also`] combines a parser with another parser that produces no
value. The result of the main parser is kept, the other parser only consumes
its items and must succeed.

Use it to attach flags or behavior to a parser without adding fields to the
result type. Chain `and_also` calls to attach more parsers.
