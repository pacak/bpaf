`bpaf` shows the item as repeatable in the usage line:

```console
bash$ many --help
Usage: many [-f=FEAT]...

Available options:
    -f, --feature=FEAT  Features to enable
    -h, --help          Prints help information
```

The parser consumes the item as many times as it appears:

```console
bash$ many -f a --feature b -f c
Options { features: ["a", "b", "c"] }
```

Without the item the parser produces an empty vector:

```console
bash$ many
Options { features: [] }
```
