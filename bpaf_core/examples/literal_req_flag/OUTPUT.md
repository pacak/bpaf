In the `--help` output `bpaf` shows the required literal in the usage line
without `[]`:

```console
bash$ literal_req_flag --help
Usage: literal_req_flag agree (intel | att | llvm)

Available options:
    -h, --help  Prints help information

Available commands:
    agree       You must agree to perform the action
    intel       Show assembly using Intel style
    att         Show assembly using AT&T style
    llvm        Show llvm-ir
```

Without the required literals the parser fails:

```console
bash$ literal_req_flag
expected 'agree', and more
```

A sum of `req_flag` parsers requires at least one of its members:

```console
bash$ literal_req_flag agree
expected 'llvm', or more
```

Presence of a literal selects the corresponding value:

```console
bash$ literal_req_flag agree intel
Options { agree: (), style: Intel }
```

Multiple literals from the same sum conflict:

```console
bash$ literal_req_flag agree att llvm
can't parse 'llvm', likely conflicts with 'att'
```
