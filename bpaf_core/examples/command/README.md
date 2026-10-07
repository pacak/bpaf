[`OptionParser::command`] turns a top level parser into a subcommand. The
command parser appears in the parent help output under "Available commands" and
gets its own help page, `app command --help`.

The [`Command`] parser provides methods to customize the subcommand:
- [`Self::help()`](Command::help) sets the text shown in the command list.
- [`Self::short()`](Command::short) and [`Self::long()`](Command::long) add
  alias names.

The derive API turns enum variants into commands with the `command` annotation.
