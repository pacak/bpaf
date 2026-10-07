`bpaf` shows the item as repeatable in the usage line:

```console
bash$ some --help
Usage: some FILE...

Available positional items:
    FILE        File to process

Available options:
    -h, --help  Prints help information
```

The parser consumes one or more items:

```console
bash$ some alpha beta gamma
Options { files: ["alpha", "beta", "gamma"] }
```

Without any items the parser reports the supplied message:

```console
bash$ some
Need at least one file to process
```
