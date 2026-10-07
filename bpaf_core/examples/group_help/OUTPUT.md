The grouped items appear under a custom title:

```console
bash$ group_help --help
Usage: group_help [--argument=ARG] [--width=W] [--height=H]

Takes a rectangle
        --width=W       Width of the rectangle
        --height=H      Height of the rectangle

Available options:
        --argument=ARG  Argument to process
    -h, --help          Prints help information
```

The group does not affect parsing:

```console
bash$ group_help --argument 1 --width 3 --height 4
Options { argument: 1, rectangle: Rectangle { width: 3, height: 4 } }
```

Without any arguments the parser uses the fallback values:

```console
bash$ group_help
Options { argument: 30, rectangle: Rectangle { width: 10, height: 10 } }
```
