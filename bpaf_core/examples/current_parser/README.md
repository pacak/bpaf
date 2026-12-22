[`Exit::current_parser`] produces a value from the parser that returned the
exit without printing output or exiting the process. It stops the nearest
enclosing parser scope from consuming further input, so remaining command line
items stay available to outer parsers. Pending sibling parsers are terminated
and enclosing combinators still follow their usual success rules.

The example implements a simple version of `ld`'s `--start-group` and
`--end-group` options. `--start-group` starts a nested parser that collects
files into a group with `many`. `--end-group` uses `Exit::current_parser` to
stop the nested parser. When `--end-group` is omitted, the nested parser
finishes at the next named item or at the end of the input and returns the
files collected so far. The outer parser collects groups together with files
that are not inside any group.
