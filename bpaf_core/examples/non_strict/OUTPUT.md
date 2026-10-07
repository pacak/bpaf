`--help` shows the `metavar` for each positional item, `ALPHA` accepts operands
only before the `--` separator:

```console
bash$ non_strict --help
Usage: non_strict ALPHA BETA

Available positional items:
    ALPHA       Help for argument alpha
    BETA        Help for argument beta

Available options:
    -h, --help  Prints help information
```

`ALPHA` and `BETA` accept the next operands wherever they appear before `--`:

```console
bash$ non_strict 42 hello
Options { alpha: 42, beta: "hello" }
```

Place `--` between the two operands: `ALPHA` takes an operand from before the
separator and `BETA` takes one from after it:

```console
bash$ non_strict 42 -- hello
Options { alpha: 42, beta: "hello" }
```

Put `--` in front of both operands, `ALPHA` rejects a value that appears after
the separator:

```console
bash$ non_strict -- 42 hello
expected '42' (ALPHA) to be on the left side of '--'
```
