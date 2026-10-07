`parse` does not change the generated `--help` message:

```console
bash$ parse --help
Usage: parse --number=N

Available options:
        --number=N  Number to double
    -h, --help      Prints help information
```

The parser transforms the parsed value and can reject it:

```console
bash$ parse --number 10
Options { number: 20 }
```

Errors from the inner parser pass through unchanged:

```console
bash$ parse --number ten
couldn't parse 'ten': invalid digit found in string
```

A value rejected by the transformation produces a custom error:

```console
bash$ parse --number 200
couldn't parse '200': 200 is too big, use a value up to 100
```
