Global options appear in a separate section in the help output:

```console
bash$ global --help
Usage: global -v COMMAND ...

Available options:
    -h, --help     Prints help information

Available commands:
    add            Add a file
    remove         Remove a file

Global options:
    -v, --verbose  Produce verbose output
```

Subcommand help pages also list the global options:

```console
bash$ global add --help
Add a file

Usage: global add FILE

Available positional items:
    FILE           File to add

Available options:
    -h, --help     Prints help information

Global options:
    -v, --verbose  Produce verbose output
```

A global option works before the subcommand:

```console
bash$ global -v add file.txt
Options { verbose: true, action: Add { file: "file.txt" } }
```

and after it:

```console
bash$ global add file.txt --verbose
Options { verbose: true, action: Add { file: "file.txt" } }
```

Parsers turned global behave the same otherwise - fallback, repetitions, etc.
Here - default value for `switch` is `false`.

```console
bash$ global remove file.txt
Options { verbose: false, action: Remove { file: "file.txt" } }
```
