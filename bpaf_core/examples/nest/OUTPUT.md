In the `--help` output `bpaf` shows the outer item and the nested items as a
block, the nested items also appear on their own:

```console
bash$ nest --help
Usage: nest --point {X Y}

Available options:
        --point X Y  Coordinates of a point
    X                X coordinate
    Y                Y coordinate
    -h, --help       Prints help information
```

The nested parser runs only after the trigger consumes its item:

```console
bash$ nest --point 1 2
Options { point: Point { x: 1, y: 2 } }
```

```console
bash$ nest 1 2
expected '--point', got '1'
```

The nested parser still enforces its own requirements:

```console
bash$ nest --point 1
expected 'Y'
```
