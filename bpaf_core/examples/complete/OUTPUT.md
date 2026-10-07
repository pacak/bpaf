`complete` does not change the parsing results or the `--help` output:

```console
bash$ complete --help
Usage: complete -n=NAME -f=FILE COLOR COUNT

Available positional items:
    COLOR            Pick a color
    COUNT            Pick a count

Available options:
    -n, --name=NAME  Specify character's name
    -f, --file=FILE  File to process
    -h, --help       Prints help information
```

```console
bash$ complete -n Yuri -f data.txt red 10
Options { name: "Yuri", file: "data.txt", color: "red", count: 10 }
```

When the shell requests completions `bpaf` filters the suggestions by the
current input:

```console
bash$ BPAF_COMPLETE_REV=10 complete --name L
Lupusregina
```

```console
bash$ BPAF_COMPLETE_REV=10 complete -n Yuri g
green
```

```console
bash$ BPAF_COMPLETE_REV=10 complete -n Yuri red 1
10
100
```

```console
bash$ BPAF_COMPLETE_REV=10 complete --name=
--name=Yuri
--name=Lupusregina
--name=Solution
--name=Shizu
--name=Entoma
```
