[`Named::flag`] maps the presence or absence of a named item to one of two
values. The present value is used when the item is on the command line or the
environment variable is set, the absent value is used otherwise.

[`Named::flag`] returns a [`Flag`] parser with two inherent methods:
- [`Self::help()`](Flag::help) adds a help message for use in `--help` output. [`Named::help()`]
  sets the same field.
- [`Self::default()`](Flag::default) - makes the flag succeed with the present
  value when the named item is absent. Use it on one of the [`req_flag`](Named::req_flag) alternatives
  in a [sum](crate::api::algebra) to make this variant the default one.

For a boolean value where presence means `true`, use [`Named::switch`] instead.
