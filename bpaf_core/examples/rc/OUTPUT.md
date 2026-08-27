The same `FILE` parser is cloned to build both subcommands:

```console
bash$ rc --help
Usage: rc COMMAND ...

Available options:
    -h, --help  Prints help information

Available commands:
    copy        Copy a file
    remove      Remove a file
```

Each subcommand parses the file with the shared definition:

```console
bash$ rc copy --help
Copy a file

Usage: rc copy FILE

Available positional items:
    FILE        File to process

Available options:
    -h, --help  Prints help information
```

```console
bash$ rc copy file.txt
Options { action: Copy { file: "file.txt" } }
```

```console
bash$ rc remove file.txt
Options { action: Remove { file: "file.txt" } }
```
