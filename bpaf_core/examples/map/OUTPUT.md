`map` does not change the generated `--help` message:

```console
bash$ map --help
Usage: map --number=N

Available options:
        --number=N  Number to double
    -h, --help      Prints help information
```

The parser doubles the parsed value:

```console
bash$ map --number 10
Options { number: 20 }
```

Errors from the inner parser pass through unchanged, the mapper never runs:

```console
bash$ map --number ten
couldn't parse 'ten': invalid digit found in string
```
