[`Argument`] parsers accept three modifier methods. Each method consumes the
argument parser and returns a parser with adjusted behavior:

- [`Self::adjacent()`](Argument::adjacent) - requires the value to be attached
  to the name with `=`. The parser rejects a value that follows as a separate
  item.
- [`Self::negative_lit()`](Argument::negative_lit) - accepts values that start
  with `-`. Without this modifier `bpaf` treats such items as names and reports
  a missing value.
- [`Self::on_missing_value()`](Argument::on_missing_value) - runs a handler when
  the name is present but its value is missing. The handler returns a value or a
  custom error message.

The modifiers compose and can be applied in any order.
