`--debug` is missing from the help output while `--secret` only disappears from
the usage line:

```console
bash$ hide --help
Usage: hide

Available options:
        --secret=VAL  Secret value
    -h, --help        Prints help information
```

Hidden parsers still parse their items:

```console
bash$ hide --debug --secret value
Options { debug: true, secret: "value" }
```

The parser still requires the hidden items:

```console
bash$ hide --debug
expected '--secret=VAL'
```
