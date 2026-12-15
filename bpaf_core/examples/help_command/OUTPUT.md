The `help` subcommand appears in the command list next to the other commands:

```console
bash$ help_command --help
Usage: help_command [-v] COMMAND ...

Available options:
    -v, --verbose  Produce verbose output
    -h, --help     Prints help information

Available commands:
    add, a         Add files
    remove         Remove files
    help           Display help for a given subcommand(s)
```

Running `help` without arguments prints the same top-level help page:

```console
bash$ help_command help
Usage: help_command [-v] COMMAND ...

Available options:
    -v, --verbose  Produce verbose output
    -h, --help     Prints help information

Available commands:
    add, a         Add files
    remove         Remove files
    help           Display help for a given subcommand(s)
```

A subcommand name prints the help page for that command:

```console
bash$ help_command help add
Add files to the index

Usage: help_command add FILE...

Available positional items:
    FILE        File to process

Available options:
    -h, --help  Prints help information
```

An unknown command path reports an error:

```console
bash$ help_command help unknown
Unrecognized command 'unknown' at 'help_command'
```

Other commands keep working:

```console
bash$ help_command add hello.txt world.txt
Options { verbose: false, action: Add(["hello.txt", "world.txt"]) }
```
