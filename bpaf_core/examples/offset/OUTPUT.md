`offset` does not change the `--help` output:

```console
bash$ offset --help
Usage: offset [--number=N] [FILE]...

Available positional items:
    FILE            Files to process

Available options:
        --number=N  Number to use
    -h, --help      Prints help information
```

The tuple contains the item position in the argument list and the parsed value.
The named argument can appear before or between positional items:

```console
bash$ offset --number 42 file1 file2
Options { number: (Some(0), 42), files: ["file1", "file2"] }
```

```console
bash$ offset file1 --number 42 file2
Options { number: (Some(1), 42), files: ["file1", "file2"] }
```

When the named argument is absent the parser uses the fallback value and the
position is `None`:

```console
bash$ offset file1 file2
Options { number: (None, 1), files: ["file1", "file2"] }
```
