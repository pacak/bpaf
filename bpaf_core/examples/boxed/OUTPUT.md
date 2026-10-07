The usage line and the options list show a single parser, the one selected at
runtime:

```console
bash$ boxed --help
Usage: boxed --distance=KM

Available options:
        --distance=KM  Distance in km
    -h, --help         Prints help information
```

The selected parser produces the value:

```console
bash$ boxed --distance 10
Options { distance: Km(10.0) }
```
