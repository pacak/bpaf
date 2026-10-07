A regular [`Positional`] parser accepts the next operand wherever it appears on
the command line. Calling [`Positional::non_strict`](Positional::non_strict)
does the opposite of [`Positional::strict`](Positional::strict): the parser only
accepts operands that appear before a `--` separator.

The example combines a `non_strict` parser with a regular one. The first operand
`ALPHA` only accepts a value before `--`. The second operand `BETA` accepts a
value anywhere.
