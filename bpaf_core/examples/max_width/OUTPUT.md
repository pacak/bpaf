The help message wraps to fit the configured width:

```console
bash$ max_width --help
Usage: max_width -i=ARG

Available options:
    -i=ARG      A very long help message
                that wraps into multiple
                lines
    -h, --help  Prints help information
```

Parsing is not affected:

```console
bash$ max_width -i 42
Options { argument: 42 }
```
