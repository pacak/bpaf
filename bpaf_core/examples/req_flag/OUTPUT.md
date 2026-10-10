In the `--help` output `bpaf` shows `req_flag` similar to a `switch` but
without `[]`:


```console
bash$ req_flag --help
Usage: req_flag --agree (--intel | --att | --llvm)

Available options:
        --agree  You must agree to perform the action
        --intel  Show assembly using Intel style
        --att    Show assembly using AT&T style
        --llvm   Show llvm-ir
    -h, --help   Prints help information
```

Without the required flag the parser fails:

```console
bash$ req_flag
expected '--agree', and more
```

A sum of `req_flag` parsers requires at least one of its members:

```console
bash$ req_flag --agree
expected '--llvm', or more
```

Presence of the flag produces its value:

```console
bash$ req_flag --agree --intel
Options { agree: (), style: Intel }
```

Multiple flags from the same sum conflict:

```console
bash$ req_flag --agree --att --llvm
'--llvm' cannot be used at the same time as '--att'
```
