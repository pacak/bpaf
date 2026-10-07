The description goes before the usage line, the header between the usage line
and the options list, and the footer after the options list:

```console
bash$ help_text --help
Short description of the program

Usage: help_text -i=ARG

This text goes before the options list.

It can contain multiple blocks.

Available options:
    -i=ARG      Argument to process
    -h, --help  Prints help information

This text goes after the options list
```

Custom texts do not affect parsing:

```console
bash$ help_text -i 42
Options { argument: 42 }
```
