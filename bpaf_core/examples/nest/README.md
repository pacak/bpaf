[`Named::nest`] consumes a named item and runs an inner parser on the following
items. The named item is required, the nested parser only sees items after it.

This is useful for grouping several arguments under a single trigger, similar to
how a [command](OptionParser::command) ships its own set of options, but without
creating a separate help page.

[`Named::nest`] creates a [`Nested`] parser that implements the [`Parser`]
trait.
