The `--help` output doesn't show anything for the fallback, the closure runs
only when the parser needs the value:

```console
bash$ fallback_with --help
Usage: fallback_with [--config=PATH]

Available options:
        --config=PATH  Path to the config file
    -h, --help         Prints help information
```

A value on the command line wins over the fallback:

```console
bash$ fallback_with --config app.toml
Options { config: "app.toml" }
```

Without a value the parser calls the closure:

```console
bash$ APP_CONFIG=from-env.toml fallback_with
Options { config: "from-env.toml" }
```

An error from the closure becomes a parsing error:

```console
bash$ fallback_with
APP_CONFIG is not set
```
