In the `--help` output `bpaf` shows modified arguments like regular ones:

```console
bash$ argument_modifiers --help
Usage: argument_modifiers -p=SPEC --num=N -o=OUTPUT

Available options:
    -p, --package=SPEC   Package to use
        --num=N          Number to process
    -o, --output=OUTPUT  Output file, `-` for stdout
    -h, --help           Prints help information
```

`adjacent` requires the value to be attached to the name with `=`:

```console
bash$ argument_modifiers -p=bpaf --num 42 -o out.txt
Options { package: "bpaf", num: 42, output: "out.txt" }
```

A value that follows as a separate item is rejected:

```console
bash$ argument_modifiers -p bpaf --num 42 -o out.txt
expected value to be adjacent to -p, try -p=bpaf
```

`negative_lit` accepts values that start with `-`, a regular argument treats
them as names:

```console
bash$ argument_modifiers -p=bpaf --num -42 -o out.txt
Options { package: "bpaf", num: -42, output: "out.txt" }
```

`on_missing_value` runs the handler when the name is present but the value is
missing:

```console
bash$ argument_modifiers -p=bpaf --num 42 --output
Options { package: "bpaf", num: 42, output: "-" }
```
