[`Parser::group_help`] moves the items of the inner parser into a titled section
of the `--help` output. Without a group `bpaf` lists the items under the default
section, for example "Available options".

The derive API applies the same grouping with the
`group_help(TITLE)` annotation.
