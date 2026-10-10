[`Named::switch`] creates a boolean flag that is `true` when the named item is
present on the command line or the environment variable is set, and `false`
otherwise. It's a shortcut for [`Named::flag(true, false)`](Named::flag).

The parser consumes at most one item, passing the same flag twice is an error - use
[repetition](crate::api::repeat) modifiers to change that.

For a boolean flag where presence means `false` or an arbitrary pair of values,
use [`Named::flag`].
