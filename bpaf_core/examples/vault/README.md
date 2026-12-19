[`Parser::vault`] shares state between parsers inside the currently executed
outer most [`OptionParser`]. It works like a global variable, but the state
belongs to the parser run instead of the process and starts empty on each run.

Use [`key!`](crate::key) macro to declare a [`Key`](crate::vault::Key) type for
each stored value. Inside the `vault` closure, store and read values through
the [`Storage`](crate::vault::Storage) methods. Returning `Err` reports a
parsing error.

See [vault](crate::vault) for more details.
