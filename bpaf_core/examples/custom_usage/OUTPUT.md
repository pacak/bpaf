The usage line shows the custom text instead of the regular rendering while the
options list stays the same:

```console
bash$ custom_usage --help
Usage: custom_usage --binary=BINARY [-p=PACKAGE]

Available options:
    -b, --binary=BIN       Binary to run
    -p, --package=PACKAGE  Package to check
    -h, --help             Prints help information
```

Parsing is not affected:

```console
bash$ custom_usage --binary app --package foo
Options { binary: Some("app"), package: Some("foo") }
```
