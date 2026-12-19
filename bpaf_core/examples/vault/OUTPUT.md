`vault` does not change the generated `--help` message:

```console
bash$ vault --help
Usage: vault [--limit=N] --value=N

Available options:
        --limit=N  Value limit
        --value=N  Checked value
    -h, --help     Prints help information
```

In the example a parser stores the limit in the vault and another parser reads
it to check the value:

```console
bash$ vault --limit 10 --value 5
Options { limit: 10, value: 5 }
```

Without `--limit` the parser uses the fallback value:

```console
bash$ vault --value 50
Options { limit: 100, value: 50 }
```

Returning an error from the `vault` closure reports a parsing error:

```console
bash$ vault --limit 10 --value 20
couldn't parse '20': value exceeds the limit
```
