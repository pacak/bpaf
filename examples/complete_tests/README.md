This example covers most of the available completions as well as how they are
being rendered in different shells.

## Zsh

First of all we get a list of all the commands - top level
```console
zsh% complete_tests <TAB>
zsh% complete_tests
flag-sum  -- A set of conflicting short and long flags
flag-prod  -- A set of non-conflicting short and long flags
commands  -- A set of conflicting commands
pos-comp  -- Positional value completion
arg-comp  -- Argument value completion
--help  -- Prints help information
```

The top command should complete up to common prefix
```console
zsh% complete_tests fl<TAB><TAB>
zsh% complete_tests flag-
flag-sum  -- A set of conflicting short and long flags
flag-prod  -- A set of non-conflicting short and long flags
```

And once there's enough to identify it - to the end
```console
zsh% complete_tests flag-s<TAB>
zsh% complete_tests flag-sum
```

A list of flags. Double tab so it lists the descriptions and starts populating them
```console
zsh% complete_tests flag-sum -<TAB><TAB>
zsh% complete_tests flag-sum --alpha
--alpha  -- Alpha: α
--beta  -- Beta: β
--gamma  -- Gamma: γ
-z  -- Zetta: ζ
--help  -- Prints help information
```

A list of flags. Double tab so it lists the descriptions and starts populating them, no single dash
```console
zsh% complete_tests flag-sum --<TAB><TAB><TAB>
zsh% complete_tests flag-sum --beta
--alpha  -- Alpha: α
--beta  -- Beta: β
--gamma  -- Gamma: γ
--help  -- Prints help information
```


Should complete the flag name
```console
zsh% complete_tests flag-sum --a<TAB>
zsh% complete_tests flag-sum --alpha
```

After choosing a variant, only the built-in help flag remains.
```console
zsh% complete_tests flag-sum --alpha <TAB>
zsh% complete_tests flag-sum --alpha --help
```


Should complete the flag name
```console
zsh% complete_tests flag-prod --a<TAB>
zsh% complete_tests flag-prod --alpha
```

but there are other flags for product
```console
zsh% complete_tests flag-prod --alpha <TAB><TAB>
zsh% complete_tests flag-prod --alpha -
--beta  -- Beta: β
--gamma  -- Gamma: γ
-z  -- Zetta: ζ
--help  -- Prints help information
```

Commands: list them by default
```console
zsh% complete_tests commands <TAB>
zsh% complete_tests commands
alpha  -- Alpha: α
beta  -- Beta: β
bak-kut-teh  -- Bak Kut Teh: 肉骨茶
gamma  -- Gamma: γ
--help  -- Prints help information
```

Commands: show common prefix
```console
zsh% complete_tests commands b<TAB><TAB>
zsh% complete_tests commands beta
beta  -- Beta: β
bak-kut-teh  -- Bak Kut Teh: 肉骨茶
```

Commands: complete the only variant
```console
zsh% complete_tests commands a<TAB>
zsh% complete_tests commands alpha
```

Positional:
```console
zsh% complete_tests pos-comp <TAB>
zsh% complete_tests pos-comp
Alice  -- Sends a message
Bob  -- Receives a message
Carol  -- Unrelated third party
Carlos  -- A different unrelated third party
Grace  -- Government representative
--help  -- Prints help information
```

Positional:
```console
zsh% complete_tests pos-comp C<TAB><TAB>
zsh% complete_tests pos-comp Car
Carol  -- Unrelated third party
Carlos  -- A different unrelated third party
```

Positional:
```console
zsh% complete_tests pos-comp A<TAB>
zsh% complete_tests pos-comp Alice
```

Argument value completion:
```console
zsh% complete_tests arg-comp --value <TAB>
zsh% complete_tests arg-comp --value
Alice  -- Sends a message
Bob  -- Receives a message
Carol  -- Unrelated third party
Carlos  -- A different unrelated third party
Grace  -- Government representative
```

Preserve the option prefix when completing an attached value:
```console
zsh% complete_tests arg-comp --value=B<TAB>
zsh% complete_tests arg-comp --value=Bob
```

## Bash

Bash completions only show candidate names, without descriptions.

Top-level commands:
```console
bash$ complete_tests <TAB><TAB>
bash$ complete_tests
flag-sum   flag-prod  commands   pos-comp   arg-comp   --help
bash$ complete_tests
```

Complete the common prefix:
```console
bash$ complete_tests fl<TAB>
bash$ complete_tests flag-
```

A list of flags:
```console
bash$ complete_tests flag-sum -<TAB><TAB>
bash$ complete_tests flag-sum -
--alpha  --beta   --gamma  -z       --help
bash$ complete_tests flag-sum -
```

Complete the only matching long flag:
```console
bash$ complete_tests flag-sum --a<TAB>
bash$ complete_tests flag-sum --alpha
```

Argument values:
```console
bash$ complete_tests arg-comp --value <TAB><TAB>
bash$ complete_tests arg-comp --value
Alice   Bob     Carol   Carlos  Grace
bash$ complete_tests arg-comp --value
```

## Fish

Fish displays descriptions next to the completion candidates.

Complete the common prefix:
```console
fish> complete_tests fl<TAB>
fish> complete_tests flag-
flag-prod  (A set of non-conflicting short and long flags)  flag-sum  (A set of conflicting short and long flags)
```

A list of flags:
```console
fish> complete_tests flag-sum -<TAB>
fish> complete_tests flag-sum -
-z  (Zetta: ζ)  --alpha  (Alpha: α)  --beta  (Beta: β)  --gamma  (Gamma: γ)  --help  (Prints help information)
```

Complete the only matching long flag:
```console
fish> complete_tests flag-sum --a<TAB>
fish> complete_tests flag-sum --alpha
```

Commands:
```console
fish> complete_tests commands <TAB>
fish> complete_tests commands
alpha        (Alpha: α)             beta   (Beta: β)   --help  (Prints help information)
bak-kut-teh  (Bak Kut Teh: 肉骨茶)  gamma  (Gamma: γ)
```

Argument values:
```console
fish> complete_tests arg-comp --value <TAB>
fish> complete_tests arg-comp --value
Alice  (Sends a message)     Carlos  (A different unrelated third party)  Grace  (Government representative)
Bob    (Receives a message)  Carol   (Unrelated third party)
```

Preserve the option prefix when completing an attached value:
```console
fish> complete_tests arg-comp --value=B<TAB>
fish> complete_tests arg-comp --value=Bob
```

## Nushell 0.116+

Complete the common prefix:
```console
nu> complete_tests fl<TAB>
nu| complete_tests flag-
flag-sum   A set of conflicting short and long flags
flag-prod  A set of non-conflicting short and long flags
```

Complete a flag and a nested command.
```console
nu> complete_tests flag-sum --a<TAB>
nu> complete_tests flag-sum --alpha
```

```console
nu> complete_tests commands al<TAB>
nu> complete_tests commands alpha
```

Commands with descriptions:
```console
nu> complete_tests commands <TAB>
nu| complete_tests commands
alpha        Alpha: α
beta         Beta: β
bak-kut-teh  Bak Kut Teh: 肉骨茶
gamma        Gamma: γ
--help       Prints help information
```

Complete a positional value.
```console
nu> complete_tests pos-comp A<TAB>
nu> complete_tests pos-comp Alice
```

Preserve the option prefix when completing an attached value.
```console
nu> complete_tests arg-comp --value=B<TAB>
nu> complete_tests arg-comp --value=Bob
```

Complete the empty word after an option and show the descriptions.
```console
nu> complete_tests arg-comp --value <TAB>
nu| complete_tests arg-comp --value
Alice   Sends a message
Bob     Receives a message
Carol   Unrelated third party
Carlos  A different unrelated third party
Grace   Government representative
```
