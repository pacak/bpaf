The `--help` output shows the fallback values:

```console
bash$ fallback_str --help
Usage: fallback_str [--jobs=N] [--level=LEVEL]

Available options:
        --jobs=N       Number of parallel jobs
                       [default: 4]
        --level=LEVEL  Log level
                       [default: "info"]
    -h, --help         Prints help information
```

Without any arguments the parser parses and uses the fallback strings:

```console
bash$ fallback_str
Options { jobs: 4, level: "info" }
```

Values on the command line override the fallbacks:

```console
bash$ fallback_str --jobs 8 --level debug
Options { jobs: 8, level: "debug" }
```

An invalid value on the command line produces an error:

```console
bash$ fallback_str --jobs banana
couldn't parse 'banana': invalid digit found in string
```
