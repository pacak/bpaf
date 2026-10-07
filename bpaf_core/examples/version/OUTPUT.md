The `--version` flag is visible in the options list but hidden from the usage
line:

```console
bash$ version --help
Usage: version -i=ARG

Available options:
    -i=ARG         Argument to process
    -V, --version  Prints version information
    -h, --help     Prints help information
```

Passing `--version` prints the version string and exits, parsing stops and the
remaining arguments are ignored:

```console
bash$ version --version
Version: 3.1415
```

Otherwise the parser works as usual:

```console
bash$ version -i 42
Options { argument: 42 }
```
