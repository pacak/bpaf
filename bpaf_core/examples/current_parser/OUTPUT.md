`Exit::current_parser` doesn't change the `--help` output:

```console
bash$ current_parser --help
Usage: current_parser [--start-group {[FILE]... [--end-group]}]... [FILE]...

Available positional items:
    FILE             File outside a group

Available options:
        --start-group [FILE]... [--end-group]  Start a group of files
    FILE             File in a group
        --end-group  End a group of files
    -h, --help       Prints help information
```

The outer parser collects groups and files outside groups:

```console
bash$ current_parser a --start-group b c --end-group d --start-group e --end-group
Options { groups: [["b", "c"], ["e"]], files: ["a", "d"] }
```

A group without files produces an empty group:

```console
bash$ current_parser --start-group --end-group
Options { groups: [[]], files: [] }
```

A group without `--end-group` collects files until the next named item or the
end of the input:

```console
bash$ current_parser --start-group a b --start-group c --end-group d
Options { groups: [["a", "b"], ["c"]], files: ["d"] }
```
