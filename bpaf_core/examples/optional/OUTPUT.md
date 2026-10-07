`bpaf` encases optional items in `[]` in the usage line:

```console
bash$ optional --help
Usage: optional [--version=VERS] [--feature=FEAT]

Available options:
        --version=VERS  Version to use
        --feature=FEAT  Feature to enable
    -h, --help          Prints help information
```

Without the items the parser produces `None`:

```console
bash$ optional
Options { version: None, feature: None }
```

With the items the parser produces `Some`:

```console
bash$ optional --version 1 --feature foo
Options { version: Some(1), feature: Some("foo") }
```

Invalid input still produces an error:

```console
bash$ optional --version banana
couldn't parse 'banana': invalid digit found in string
```
