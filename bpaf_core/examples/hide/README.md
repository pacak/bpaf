[`Parser::hide`] removes the inner parser and its items from the `--help` output
and the usage line. [`Parser::hide_usage`] removes the item from the usage line
only, `bpaf` still lists it under "Available options".

Hidden parsers still parse their items, aliases and environment variables.

The derive API applies the same hiding with the `hide` and `hide_usage`
annotations.
