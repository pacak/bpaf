The captured output has no colors because it doesn't go to a terminal. On a
terminal `bpaf` renders the help message with the custom scheme:

```console
bash$ colorscheme --help
Usage: colorscheme -i=ARG

Available options:
    -i=ARG      Argument to process
    -h, --help  Prints help information
```

Parsing is not affected:

```console
bash$ colorscheme -i 42
Options { argument: 42 }
```
