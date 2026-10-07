The usage line shows the custom text:

```console
bash$ usage --help
Usage: app -i ARG

Available options:
    -i=ARG      Argument to process
    -h, --help  Prints help information
```

Parsing is not affected:

```console
bash$ usage -i 42
Options { argument: 42 }
```

With no arguments at all the parser prints the help message instead of a
missing item error:

```console
bash$ usage
Usage: app -i ARG

Available options:
    -i=ARG      Argument to process
    -h, --help  Prints help information
```
