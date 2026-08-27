The `--help` output shows the custom `--version` flag next to the regular
options:

```console
bash$ then_exit --help
Usage: then_exit --number=N

Available options:
        --number=N  Number to process
        --version   Print version information
    -h, --help      Prints help information
```

Passing `--version` makes the parser succeed and print the message:

```console
bash$ then_exit --version
Current version is 1.0, compiled from commit deadbeef
```

The regular parser works as usual:

```console
bash$ then_exit --number 42
Options { number: 42 }
```
