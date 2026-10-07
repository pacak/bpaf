`bpaf` renders the alternatives in the usage line:

```console
bash$ or_else --help
Usage: or_else (--apple | --banana | --orange)

Available options:
        --apple   Pick an apple
        --banana  Pick a banana
        --orange  Pick an orange
    -h, --help    Prints help information
```

The parser picks the alternative that matches the input:

```console
bash$ or_else --banana
Options { desert: Banana }
```

Without any of the alternatives the parser reports an error:

```console
bash$ or_else
expected '--orange', or more
```

Two alternatives from the same sum conflict:

```console
bash$ or_else --apple --orange
'--orange' cannot be used at the same time as '--apple'
```
