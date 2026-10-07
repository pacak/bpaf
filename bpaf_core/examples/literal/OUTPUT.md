Help output displays the primary short and long names, literal parsers show up
as commands:

```console
bash$ literal --help
Usage: literal [f] item [s] [set {KEY VAL}]

Available options:
    -h, --help   Prints help information

Available commands:
    flag, f      literal optional boolean flag
    item         literal required flag
    style, s     literal flag with a value
    set KEY VAL  Set a key-value pair
    KEY          Key to set
    VAL          Value to set
```

Matching works in any order across independent literal parsers:

```console
bash$ literal item flag
Options { flag: true, item: 32, style: Att, set: None }
```

```console
bash$ literal flag item
Options { flag: true, item: 32, style: Att, set: None }
```

The `"flag"` parser is optional and defaults to `false` when absent, while the
`"style"` parser defaults to its absent value:

```console
bash$ literal item
Options { flag: false, item: 32, style: Att, set: None }
```

Presence of `"flag"` and `"style"` switches both parsers to their present
values:

```console
bash$ literal item flag style
Options { flag: true, item: 32, style: Intel, set: None }
```

Parser for `"item"` is required:

```console
bash$ literal flag
expected 'item'
```

`"set"` runs the nested parser after consuming the literal, the nested parser
is optional here:

```console
bash$ literal item set key value
Options { flag: false, item: 32, style: Att, set: Some(("key", "value")) }
```
