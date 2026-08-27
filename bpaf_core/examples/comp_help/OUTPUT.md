The `--help` output shows the full help messages:

```console
bash$ comp_help --help
Usage: comp_help [-v] -o=FILE

Available options:
    -v, --verbose      Print detailed information about every processed file
    -o, --output=FILE  Write the processed results to the given file instead of standard output
    -h, --help         Prints help information
```

The parser accepts the same arguments:

```console
bash$ comp_help -v -o out.txt
Options { verbose: true, output: "out.txt" }
```

Shell completion shows the shorter descriptions from `comp_help`:

```console
zsh% comp_help --<TAB>
zsh% comp_help --
--help  -- Prints help information
--output  -- output file
--verbose  -- verbose output
```
