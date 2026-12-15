[`Parser::anchor_start`] makes the inner parser only accept its item at the
start of the command line, before the other parsers run.

Use it for flags or keywords that must come first. The anchored parser doesn't
recognize its item after any leading item. Multiple anchored parsers run
sequentially in the order they appear, and each runs only once. The anchored
parser keeps its own missing item behavior: a `switch` stays optional and
produces `false` when absent, while a required item must be at the start.
