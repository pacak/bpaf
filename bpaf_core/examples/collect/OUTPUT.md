`bpaf` marks collected items with `...` in the usage line:

```console
bash$ collect --help
Usage: collect [--argument=ARG]... [--switch]...

Available options:
        --argument=ARG  Argument to process
        --switch        Some switch
    -h, --help          Prints help information
```

The parser runs the inner parser as many times as needed and collects the
values into a set, duplicates are dropped:

```console
bash$ collect --argument 1 --argument 2 --argument 1 --switch
Options { arguments: {1, 2}, switches: {true} }
```

Without any items the parser produces empty sets:

```console
bash$ collect
Options { arguments: {}, switches: {false} }
```
