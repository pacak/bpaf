The callback moves the items of the inner parser under a custom section:

```console
bash$ help_callback --help
Usage: help_callback [-v] FILE

Configuration
    -v, --verbose  Print more details
    FILE           File to process

Available options:
    -h, --help     Prints help information
```

Parsing is not affected by the callback:

```console
bash$ help_callback --verbose file.txt
Options { verbose: true, file: "file.txt" }
```
