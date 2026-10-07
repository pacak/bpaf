Shell completion suggests possible values for a parser as the user types. Attach
a completer to an argument, positional or `any` parser with one of the
`complete` methods:

- [`Argument::complete`](crate::api::primitives::Argument::complete) for named
  arguments.
- [`Positional::complete`](crate::api::primitives::Positional::complete) for
  positional items.
- [`Anything::complete`](crate::api::primitives::Anything::complete) for parsers
  created with [`any`](crate::any).

A completer implements [`Completer`](crate::complete::Completer). `bpaf`
provides implementations for commonly used types and closures:

- `&[&str]` and `&[(&str, &str)]` suggest items from a static slice.
- `Vec<String>` and `Vec<(String, String)>` suggest items from an owned vector.
- `Fn(&str) -> Vec<(String, Option<String>)>` filters suggestions by the current
  input.
- [`Fs`](crate::complete::Fs) completes file system paths, optionally with a
  prefix or suffix mask.

Completion does not affect parsing results or the `--help` output.
