`bpaf` shows the item as a regular one in the usage line:

```console
bash$ last --help
Usage: last -f=FEAT...

Available options:
    -f, --feature=FEAT  Feature to enable
    -h, --help          Prints help information
```

The parser keeps only the last value:

```console
bash$ last -f a --feature b -f c
Options { feature: "c" }
```

Without the item the parser reports a missing one:

```console
bash$ last
expected '--feature=FEAT'
```
