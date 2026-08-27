The `--help` output stays unchanged:

```console
bash$ or_exit --help
Usage: or_exit [--number=N]

Available options:
        --number=N  Number to process
    -h, --help      Prints help information
```

A missing value uses the fallback and parsing succeeds:

```console
bash$ or_exit
Options { number: 0 }
```

```console
bash$ or_exit --number 42
Options { number: 42 }
```

A parse failure goes through the closure instead of the default error message:

```console
bash$ or_exit --number nope
error: couldn't parse 'nope': invalid digit found in string
```
