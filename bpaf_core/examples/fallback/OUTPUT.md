The `--help` output shows the fallback values using the chosen format:

```console
bash$ fallback --help
Usage: fallback [--name=NAME] [--jobs=N] [--verbosity=V]

Available options:
        --name=NAME    Name to greet
                       [default: World]
        --jobs=N       Number of parallel jobs
                       [4 jobs]
        --verbosity=V  Verbosity level
                       [default: "info"]
    -h, --help         Prints help information
```

Without any arguments the parser uses all the fallback values:

```console
bash$ fallback
Options { name: "World", jobs: 4, verbosity: "info" }
```

Arguments with values on the command line override the fallbacks:

```console
bash$ fallback --name Bob --jobs 8
Options { name: "Bob", jobs: 8, verbosity: "info" }
```

The fallback doesn't cover a missing value after the name:

```console
bash$ fallback --name
'--name' expects a value 'NAME'
```

Errors caused by invalid input also pass through:

```console
bash$ fallback --jobs banana
couldn't parse 'banana': invalid digit found in string
```
