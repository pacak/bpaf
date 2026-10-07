`bpaf` shows the count as a repeatable item in the usage line:

```console
bash$ count --help
Usage: count [-v]...

Available options:
    -v, --verbose  Increase the verbosity level
    -h, --help     Prints help information
```

Without the flag the parser produces zero:

```console
bash$ count
Options { verbosity: 0 }
```

Each occurrence increments the count, short flags can be grouped:

```console
bash$ count -vvv
Options { verbosity: 3 }
```

```console
bash$ count --verbose --verbose
Options { verbosity: 2 }
```
