[`Command::lazy`] lets a command consume only its adjacent items and leaves the
rest available to parsers outside the command. Combining the command parser
with [`Parser::many`] allows chaining multiple commands sequentially, and the
remaining items can be mixed with top-level options and positional arguments.

Without `lazy`, unconsumed items after the command is done parsing are an error.
