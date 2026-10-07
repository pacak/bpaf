The parent help output lists the available commands:

```console
bash$ command --help
Usage: command [-v] COMMAND ...

Available options:
    -v, --verbose  Produce verbose output
    -h, --help     Prints help information

Available commands:
    add, a         Add files
    remove         Remove files
```

Each command has its own help page:

```console
bash$ command add --help
Add files to the index

Usage: command add FILE...

Available positional items:
    FILE        File to process

Available options:
    -h, --help  Prints help information
```

The command runs only the options that belong to it:

```console
bash$ command add file1 file2
Options { verbose: false, action: Add(["file1", "file2"]) }
```

Hidden aliases work as well:

```console
bash$ command -v rm file1
Options { verbose: true, action: Remove(["file1"]) }
```

A command with a missing argument reports the error from its own parser:

```console
bash$ command add
Need at least one file
```
