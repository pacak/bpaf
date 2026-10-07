`guard` does not change the generated `--help` message:

```console
bash$ guard --help
Usage: guard --number=N

Available options:
        --number=N  Number to process
    -h, --help      Prints help information
```

Values that satisfy the predicate pass through:

```console
bash$ guard --number 5
Options { number: 5 }
```

Values that fail the predicate produce the supplied message:

```console
bash$ guard --number 42
'--number 42': Values greater than 10 are only available in the DLC pack!
```
