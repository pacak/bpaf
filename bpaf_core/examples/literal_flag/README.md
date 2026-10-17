[`Literal::flag`] maps the presence or absence of the literal to one of two
values: `bpaf` uses the present value when the literal is on the command line,
the absent value otherwise.

[`Literal::switch`] is a shortcut for a boolean [`flag`](Literal::flag) that
uses `true` and `false`.

Both methods produce a [`Keyword`] parser. [`Keyword::help`] attaches a help
message after finalization, [`Literal::help`] sets the same field before
finalization.

For a flag with no absent value, use [`Literal::req_flag`].
