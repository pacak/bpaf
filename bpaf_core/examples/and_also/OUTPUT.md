The `--help` output shows both parsers together:

```console
bash$ and_also --help
Usage: and_also -f=FILE --force

Available options:
    -f, --file=FILE  File to remove
        --force      Remove without confirmation
    -h, --help       Prints help information
```

Both parser must succeed - without `--force` the parser reports the missing item:

```console
bash$ and_also -f file
expected '--force'
```

Similarly without `-f` the parser reports the missing file:

```console
bash$ and_also --force
expected '--file=FILE'
```

When both parsers succeed the result comes from the first parser:

```console
bash$ and_also -f file --force
Options { file: "file" }
```
