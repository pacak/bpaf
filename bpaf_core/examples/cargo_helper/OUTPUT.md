Running the parser directly works as usual:

```console
bash$ cargo_helper --argument 15
Options { argument: 15 }
```

When cargo invokes the plugin it passes the command name first, the helper
strips it:

```console
bash$ cargo_helper pretty --argument 15
Options { argument: 15 }
```

The command name doesn't show up in the help output:

```console
bash$ cargo_helper --help
Usage: cargo_helper --argument=ARG

Available options:
        --argument=ARG  Argument to process
    -h, --help          Prints help information
```
