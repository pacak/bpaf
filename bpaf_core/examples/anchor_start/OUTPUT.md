```console
bash$ anchor_start --help
Usage: anchor_start [--verbose] FILE

Available positional items:
    FILE           File to process

Available options:
        --verbose  Print more details
    -h, --help     Prints help information
```

The parser recognizes the anchored flag at the start of the command line:

```console
bash$ anchor_start --verbose file.txt
Options { verbose: true, file: "file.txt" }
```

Without the flag the anchored switch produces `false`:

```console
bash$ anchor_start file.txt
Options { verbose: false, file: "file.txt" }
```

The anchored parser doesn't recognize the flag after the positional item:

```console
bash$ anchor_start file.txt --verbose
'--verbose' is not expected in this context
```
