In the `--help` output `bpaf` shows flags with no attached metavar:

```console
bash$ flag --help
Usage: flag [--decision] [--release | --debug]

Available options:
        --decision  Positive decision
        --release   Build in release mode
        --debug     Build in debug mode
    -h, --help      Prints help information
```

`flag` maps presence to the first value and absence to the second one:

```console
bash$ flag --decision
Options { decision: Yes, mode: Debug }
```

```console
bash$ flag
Options { decision: No, mode: Debug }
```

`default` makes the `--debug` flag succeed with its present value when neither
of the mode flags is present:

```console
bash$ flag --release
Options { decision: No, mode: Release }
```

```console
bash$ flag --debug
Options { decision: No, mode: Debug }
```

Only one flag from a sum can be present:

```console
bash$ flag --release --debug
'--debug' cannot be used at the same time as '--release'
```
