`OptionParser` adds `--help` handling on top of the composed parser:

```console
bash$ to_options --help
Usage: to_options -i=ARG

Available options:
    -i=ARG      Argument to process
    -h, --help  Prints help information
```

```console
bash$ to_options -i 42
Options { argument: 42 }
```

Without the required argument the parser prints an error and exits with a
non-zero code:

```console
bash$ to_options
expected '-i=ARG'
```
