In the `--help` output a `switch` looks like a flag with no attached metavar:

```console
bash$ switch --help
Usage: switch [-v] [--release]

Available options:
    -v, --verbose  Produce verbose output
        --release  Build artifacts in release mode
    -h, --help     Prints help information
```

Without the named item the parser produces `false`:

```console
bash$ switch
Options { verbose: false, release: false }
```

Presence of the named item produces `true`, the order doesn't matter:

```console
bash$ switch -v --release
Options { verbose: true, release: true }
```

A `switch` consumes at most one item:

```console
bash$ switch -v -v
argument '-v' cannot be used multiple times in this context
```
