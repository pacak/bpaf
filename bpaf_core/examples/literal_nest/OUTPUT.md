In the `--help` output `bpaf` shows the outer literal and the nested items as a
block, the nested items also appear on their own:

```console
bash$ literal_nest --help
Usage: literal_nest set {KEY VAL}

Available options:
    -h, --help   Prints help information

Available commands:
    set KEY VAL  Set a key-value pair
    KEY          Key to set
    VAL          Value to set
```

The nested parser runs only after the trigger consumes its literal:

```console
bash$ literal_nest set key value
Options { set: ("key", "value") }
```

```console
bash$ literal_nest key value
expected 'set', got 'key'
```

The nested parser still enforces its own requirements:

```console
bash$ literal_nest set key
expected 'VAL'
```
