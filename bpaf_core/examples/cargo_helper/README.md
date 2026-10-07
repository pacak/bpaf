[`cargo_helper`] makes a parser usable as a `cargo` subcommand. When invoked as
`cargo pretty`, cargo spawns the plugin as `cargo-pretty pretty ...` and passes
the command name as the first argument. The helper strips the leading name when
it matches, so the parser sees the same arguments in both invocations. The name
doesn't show up in the help output.

The derive API applies the same handling when the `options` annotation gets a
name: `#[bpaf(options("pretty"))]`.
