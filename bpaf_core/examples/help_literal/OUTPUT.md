The `verbose` option uses a custom help entry that lists all its aliases:

```console
bash$ help_literal --help
Usage: help_literal [-v] FILE

Available positional items:
    FILE                   File to process

Available options:
    -v, --verbose, --loud  Print more details
    -h, --help             Prints help information
```

Parsing is not affected by the literal help text:

```console
bash$ help_literal --loud file.txt
Options { verbose: true, file: "file.txt" }
```
