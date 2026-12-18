`lazy` doesn't affect the `--help` output:

```console
bash$ lazy --help
Usage: lazy [-p] [COMMAND ...]...

Available options:
    -p, --premium  Opt in for premium services
    -h, --help     Prints help information

Available commands:
    eat            Performs eating action
    drink          Performs drinking action
    sleep          Performs taking a nap action
```

Since commands are `lazy`, `many` can chain several of them in sequence:

```console
bash$ lazy eat Fastfood drink --coffee sleep --time=5
Options { premium: false, commands: [Eat("Fastfood"), Drink { coffee: true }, Sleep { time: 5 }] }
```

They can also be mixed with top-level options:

```console
bash$ lazy sleep --time 10 --premium eat 'Bak Kut Teh' drink
'Kut' is not expected in this context
```

Top-level options cannot appear inside the arguments of a command (unless [`global`](crate::Parser::global),
because the command only consumes adjacent items:

```console
bash$ lazy sleep --time 10 eat --premium 'Bak Kut Teh' drink
expected 'FOOD'
```

Each command still keeps its own help page:

```console
bash$ lazy drink --help
Performs drinking action

Usage: lazy drink [--coffee]

Available options:
        --coffee  Are you going to drink coffee?
    -h, --help    Prints help information
```
