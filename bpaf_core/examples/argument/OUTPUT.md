In the `--help` output `bpaf` shows the name and the metavar separated by `=`:

```console
bash$ argument --help
Usage: argument -n=NAME [--age=AGE]

Available options:
    -n, --name=NAME  Specify user name
        --age=AGE    Specify user age
                     [default: 18]
    -h, --help       Prints help information
```

The value can follow the name as a separate item or be attached with `=`:

```console
bash$ argument --name=Bob --age 12
Options { name: "Bob", age: 12 }
```

A short name also accepts a value directly adjacent to it:

```console
bash$ argument -nBob
Options { name: "Bob", age: 18 }
```

A missing value produces an error even when the parser has a fallback, use
[`Argument::on_missing_value`] to handle this scenario specifically:

```console
bash$ argument --name
'--name' expects a value 'NAME'
```
