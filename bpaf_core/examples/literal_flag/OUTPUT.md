In the `--help` output literal flags appear as commands:

```console
bash$ literal_flag --help
Usage: literal_flag [verbose] [style]

Available options:
    -h, --help  Prints help information

Available commands:
    verbose     Produce verbose output
    style       Assembly syntax
```

Without the literals the parser produces the absent values:

```console
bash$ literal_flag
Options { verbose: false, style: Att }
```

Presence of a literal selects the present value:

```console
bash$ literal_flag verbose
Options { verbose: true, style: Att }
```

```console
bash$ literal_flag style
Options { verbose: false, style: Intel }
```

Independent literals combine in a single command line:

```console
bash$ literal_flag verbose style
Options { verbose: true, style: Intel }
```

Literals match bare items, `--` is not part of the name:

```console
bash$ literal_flag --verbose
'--verbose' is not expected in this context
```
