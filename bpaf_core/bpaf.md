Derive macro documentation

## Intro

The `Bpaf` derive macro uses `#[bpaf]` annotation and the result is a function that produces an [`impl Parser`](crate::Parser) or [`OptionParser`](crate::OptionParser). Annotation can be used in several places:

```ignore
#[derive(Bpaf)]
#[bpaf(...)] // <- at the outer level
enum Options {
    #[bpaf(...)] // <- at the variant level
    Variant {
        #[bpaf(...)] // <- at the field level
        field: Type,
        ...
    }
    ...
}
```

At the outer level first keyword decides exactly what gets generated, for simple parsers that's usually [`options`](#options). `Bpaf` treats missing keyword as an implicit [`construct`](#construct). See [Construction modes](#modes) for a full list.

Keywords and the order of items in derive macro mimic closely those of the combinatoric API. The order usually goes `CONSUMER-PREFIX` `CONSUMER` `CONSUMER-ATTRIBUTES` `POSTPROCESSING`. Keywords are separated by a comma (`,`), some take arguments, some are valid by themselves.

At the outer level you can specify [shared top level annotations](#shared) to change the name of a generated function or to make it module private.

`Bpaf` uses rustdoc comments to generate help messages and descriptions unless overwritten with [`help`](#help)/[`descr`](#descr)/etc or disabled with [`ignore_rustdoc`](#ignore_rustdoc).

## TODO: Need to document

- implicit/explicit constructor
- implicit/explicit repetitions
- keeping track of the output type
- ignore_rustdoc is not top level shared
- should help_parser take both expr and path?



## <a id="modes">Construction modes</a>

Out of all the construction modes `Bpaf` supports you are most likely need to use the [`options`](#options) to generate the top level `OptionParser` or a [`construct`](#construct), usually implicit. After mode specific keywords you can use [postprocessing](#postprocessing).

- [`options`](#optionparser) - generates a top level [`OptionParser`](crate::OptionParser).
- [`generate`](#generate) - generates a composable [`impl Parser<Output = Type>`](crate::Parser), this is also default when the mode is not specified.
- [`command`](#command) - generates a [`Parser`](crate::Parser) for the inner part, then wraps it into a [`command`](crate::OptionParser::command) with the name based on a type.
- [`literal`](#nestlit) - similar to `command`, but the inner parser is wrapped into [`Literal::nest`](crate::api::primitives::Literal::nest).
- [`nest`](#nestlit) - similar to `command`, but the inner parser is wrapped into a [`Named::nest`](crate::api::primitives::Named::nest).


## <a id="optionparser">Option parser</a>

Generates an [`OptionParser`](crate::OptionParser). `Bpaf` splits the rust doc comment by a blank line into blocks used for [`descr`](crate::OptionParser::descr), [`header`](crate::OptionParser::header) and [`footer`](crate::OptionParser::footer).
            You can override each part with [`descr`](#descr), [`header`](#header) or [`footer`](#footer). 
### `options`


`options` accepts an optional parameter - a name used for [`cargo_helper`](crate::cargo_helper), usually not needed unless you are implementing a cargo plugin.
- `options`
- `options("string")`

### `max_width`


sets maximum width of the console output, see [`OptionParser::max_width`](crate::OptionParser::max_width). `EXPR` can be a numeric literal or an expression that evaluates to `usize`.
- `max_width(EXPR)`

### `help_parser`


sets a custom parser for the `--help` flag, see [`OptionParser::help_parser`](crate::OptionParser::help_parser). `EXPR` must be of type `impl Parser<Output = Help> + 'static`.
- `help_parser(EXPR)`

### `colorscheme`


sets the color scheme used by the help/error messages, see [`OptionParser::colorscheme`](crate::OptionParser::colorscheme). `EXPR` must evaluate to [`&'static Colorscheme`](crate::help::Colorscheme).
- `colorscheme(EXPR)`

### `version`


sets a version string, enables the `--version` flag. With just `version` - it defaults to `env!("CARGO_PKG_VERSION")`,
            see [`OptionParser::version`](crate::OptionParser::version). `EXPR` must
            evaluate to `&'static str`.
- `version`
- `version(EXPR)`


## <a id="ophelp">Option parser, shared</a>

Those annotations are used configure the generated `OptionParser`, they are
            valid in `options` and `command` modes.

### `usage`


replace the auto generated usage line, see [`OptionParser::usage`](crate::OptionParser::usage)
- `usage(EXPR)`

### `fallback_to_usage`


use the usage line as the help message when the parser fails, see [`OptionParser::fallback_to_usage`](crate::OptionParser::fallback_to_usage)
- `fallback_to_usage`

### `descr`


short description of the parser, shown at the top of the help message, see [`OptionParser::descr`](crate::OptionParser::descr)
- `descr(EXPR)`

### `header`


extra text shown between the usage line and the options, see [`OptionParser::header`](crate::OptionParser::header)
- `header(EXPR)`

### `footer`


extra text shown at the end of the help message, see [`OptionParser::footer`](crate::OptionParser::footer)
- `footer(EXPR)`


## <a id="command">Subcommand parser</a>

In addition to annotations listed here `command` also accepts [Shared `OptionParser` help](#ophelp). `Bpaf` adds `short` and `long` aliases in addition to the first long name.
### `command`


turn the type into a subcommand. This annotation can be used at the
            top level and on enum variants, see [`OptionParser::command`](crate::OptionParser::command)
- `command`
- `command("string")`

### `help`


help message for the command, see [`Command::help`](crate::api::composite::Command::help)
- `help(EXPR)`

### `lazy`


let the parser continue after the command, see [`Command::lazy`](crate::api::composite::Command::lazy)
- `lazy`

### `short`


add a short name, `short('c')` or derive it from the field or type name. Depending on a context it corresponds to one of those methods: [`Named::short`](crate::Named::short), [`Literal::short`](crate::api::primitives::Literal::short) or [`Command::short`](crate::api::composite::Command::short)
- `short`
- `short('c')`

### `long`


add a long name, `long("name")` or derive it from the field or type name. Depending on a context it corresponds to one of those methods: [`Named::long`](crate::Named::long), [`Literal::long`](crate::api::primitives::Literal::long) or [`Command::long`](crate::api::composite::Command::long)
- `long`
- `long("string")`


## <a id="construct">`construct`</a>

### `construct`


explicit marker of the construct mode, combines the fields into a parser without making it an `OptionParser`, see [`construct!`](crate::construct). `Bpaf` uses this mode if mode annotation is missing.
- `construct`


## <a id="nestlit">`nest` and `literal`</a>

Both `nest` and `literal` [construct](#construct) the inner parser then wrap it in either [`Named::req_flag`](crate::api::primitives::Named::req_flag) or [`Literal::req_flag`](crate::api::primitives::Literal::req_flag). Both variants take extra aliases with `short` and `long` annotations.
### `literal`


generate the inner parser and wrap it into a [`Nested`](crate::api::composite::Nested) using
            [`Literal::nest`](crate::api::primitives::Literal::nest)
- `literal`
- `literal("string")`

### `nest`


generate the inner parser and wrap it into a [`Nested`](crate::api::composite::Nested) using
            [`Named::nest`](crate::api::primitives::Named::nest)
- `nest`

### `short`


add a short name, `short('c')` or derive it from the field or type name. Depending on a context it corresponds to one of those methods: [`Named::short`](crate::Named::short), [`Literal::short`](crate::api::primitives::Literal::short) or [`Command::short`](crate::api::composite::Command::short)
- `short`
- `short('c')`

### `long`


add a long name, `long("name")` or derive it from the field or type name. Depending on a context it corresponds to one of those methods: [`Named::long`](crate::Named::long), [`Literal::long`](crate::api::primitives::Literal::long) or [`Command::long`](crate::api::composite::Command::long)
- `long`
- `long("string")`


## <a id="shared">Shared top level annotations</a>

Those annotations are valid for every top level mode.
### `generate`


produce a function with this name instead of deriving it from the `struct`/`enum` name
- `generate(IDENT)`

### `private`


make the generated function private to the module
- `private`

### `ignore_rustdoc`


ignore the doc comment when generating the help message. You can provide a replacement with [`help`](#help) or [`descr`](#descr)* annotations.
- `ignore_rustdoc`


## <a id="varann">Variant annotations</a>

Variants take some of the top level annotations: [subcommands](#subcommand-parser), [construct (or implicit construct)](#construct), [nested and literal](#nestlit), [postprocessing](#pp).
### `skip`


should be used at the variant level. `Bpaf` will skip generating parser for this variant
- `skip`


## <a id="consumers">Consumers</a>

Annotations that select the parser for a field and customize it. Without an explicit consumer it is derived from the field type and name - named fields are usually parsed with named arguments or flags,
            unnamed fields - with positional. Use [`literal`](#lconsumers) as a
            name prefix to parse a bare item instead. `Bpaf` handles `Option`, and
            `Vec` fields with corresponding repetition options.

## <a id="nconsumers">Named consumers</a>

### `short`


add a short name, `short('c')` or derive it from the field or type name. Depending on a context it corresponds to one of those methods: [`Named::short`](crate::Named::short), [`Literal::short`](crate::api::primitives::Literal::short) or [`Command::short`](crate::api::composite::Command::short)
- `short`
- `short('c')`

### `long`


add a long name, `long("name")` or derive it from the field or type name. Depending on a context it corresponds to one of those methods: [`Named::long`](crate::Named::long), [`Literal::long`](crate::api::primitives::Literal::long) or [`Command::long`](crate::api::composite::Command::long)
- `long`
- `long("string")`

### `env`


read the value from an environment variable, see [`env`](crate::env)
- `env(EXPR)`

### `argument`


parse an option argument, type and metavar can be skipped, see [`Named::argument`](crate::api::primitives::Named::argument). This annotation can be followed by [argument modifiers](#modarg).
- `argument`
- `argument("string")`
- `argument::<TYPE>`
- `argument::<TYPE>("string")`

### `switch`


a boolean flag, present or absent, see [`Named::switch`](crate::api::primitives::Named::switch)
- `switch`

### `flag`


a flag with a value for present and absent states, see [`Named::flag`](crate::api::primitives::Named::flag)
- `flag(EXPR, EXPR)`

### `req_flag`


a flag that has to be present, see [`Named::req_flag`](crate::api::primitives::Named::req_flag). This annotation can be followed by [`debug`](#debug)]
- `req_flag(EXPR)`


## <a id="lconsumers">Literal consumers</a>

Start the annotation with `literal` to match a bare item - without a leading `--` - instead of a named argument. The name can be given explicitly or derived from the field name. Follow it with `switch`, `flag`, `req_flag` or `argument` from [named consumers](#nconsumers), optionally adding `short`, `long` and `env`. Without an explicit consumer a `bool` field uses `switch`, a `()` field uses `req_flag(())` and other fields use `argument`. An environment variable makes a literal flag present or supplies the value for a literal argument.

### `literal`


a literal matcher, name can be derived from the field or variant
- `literal`
- `literal("string")`


## <a id="modarg">Modifiers for `argument`</a>

### `adjacent`


require the value to be adjacent to the argument name, see [`Argument::adjacent`](crate::api::primitives::Argument::adjacent)
- `adjacent`

### `negative_lit`


accept literals starting with `-` as argument values, see [`Argument::negative_lit`](crate::api::primitives::Argument::negative_lit)
- `negative_lit`

### `on_missing_value`


a closure to handle the case when the name is present, but the value is not, see [`Argument::on_missing_value`](crate::api::primitives::Argument::on_missing_value)
- `on_missing_value(EXPR)`

### `complete`


enable shell completion for this parser, see [`Argument::complete`](crate::api::primitives::Argument::complete), [`Positional::complete`](crate::api::primitives::Positional::complete) and [`Anything::complete`](crate::api::primitives::Anything::complete)
- `complete(EXPR)`


## <a id="modflag">Modifiers for `flag`</a>

### `default`


use the present value as the default when the flag is absent, see [`Flag::default`](crate::api::primitives::Flag::default). Usually makes sense to use it on one of enum unit variants to make it default
- `default`


## <a id="pconsumers">Positional consumers</a>

### `positional`


parse an operand, type and metavar can be skipped, see [`positional`](crate::positional)
- `positional`
- `positional("string")`
- `positional::<TYPE>`
- `positional::<TYPE>("string")`

### `any`


parse an arbitrary item with a custom check, see [`any`](crate::any)
- `any("string", EXPR)`
- `any::<TYPE, TYPE>("string", EXPR)`

### `any_from_str`


parse an arbitrary item with `FromStr`, see [`any_from_str`](crate::any_from_str)
- `any_from_str("string")`
- `any_from_str::<TYPE>("string")`

### `pure`


produce a fixed value, see [`pure`](crate::pure)
- `pure(EXPR)`

### `pure_with`


produce a value by calling a closure, see [`pure_with`](crate::pure_with)
- `pure_with(EXPR)`

### `strict`


make the positional parser only accept operands after `--`, see [`Positional::strict`](crate::api::primitives::Positional::strict)
- `strict`

### `non_strict`


make positional parser parser only accept operands before `--`, see [`Positional::non_strict`](crate::api::primitives::Positional::non_strict)
- `non_strict`

### `posix`


Switch this positional parser to use POSIX style restrictions, see [`Positional::posix`](crate::api::primitives::Positional::posix)
- `posix`

### `complete`


enable shell completion for this parser, see [`Argument::complete`](crate::api::primitives::Argument::complete), [`Positional::complete`](crate::api::primitives::Positional::complete) and [`Anything::complete`](crate::api::primitives::Anything::complete)
- `complete(EXPR)`

### `complete`


enable shell completion for this parser, see [`Argument::complete`](crate::api::primitives::Argument::complete), [`Positional::complete`](crate::api::primitives::Positional::complete) and [`Anything::complete`](crate::api::primitives::Anything::complete)
- `complete(EXPR)`

### `external`


use a separately defined parser from a function or derive from the field name
- `external`
- `external(EXPR)`


## <a id="chelp">Customizing help</a>

### `help`


help message for the parser, see [`Named::help`](crate::api::primitives::Named::help); for commands it sets the command help, see [`Command::help`](crate::api::composite::Command::help)
- `help(EXPR)`

### `ignore_rustdoc`


ignore the doc comment when generating the help message. You can provide a replacement with [`help`](#help) or [`descr`](#descr)* annotations.
- `ignore_rustdoc`


## <a id="rep">Repetition</a>

Annotations that repeat the field parser or wrap its output. `Option` and `Vec` fields get `optional` and `many` automatically.

### `many`


collect zero or more values, see [`Parser::many`](crate::Parser::many)
- `many`

### `optional`


make the value optional, see [`Parser::optional`](crate::Parser::optional)
- `optional`

### `some`


collect one or more values, see [`Parser::some`](crate::Parser::some)
- `some("string")`

### `count`


count how many times the parser succeeded, see [`Parser::count`](crate::Parser::count)
- `count`

### `last`


keep only the last value, see [`Parser::last`](crate::Parser::last)
- `last`

### `collect`


collect values into a [`FromIterator`], see [`Parser::collect`](crate::Parser::collect)
- `collect`
- `collect::<TYPE>`


## <a id="pp">Postprocessing</a>

Annotations applied after the consumer or mode parser is built, in the order written.

### `map`


apply a function to the parsed value, see [`Parser::map`](crate::Parser::map)
- `map(EXPR)`
- `map::<TYPE>(EXPR)`

### `parse`


parse the value with a custom function, see [`Parser::parse`](crate::Parser::parse)
- `parse(EXPR)`
- `parse::<TYPE>(EXPR)`

### `vault`


share state between parsers in the current parser run, see [`Parser::vault`](crate::Parser::vault)
- `vault(EXPR)`
- `vault::<TYPE>(EXPR)`

### `guard`


check the parsed value, the message is shown when the check fails, see [`Parser::guard`](crate::Parser::guard)
- `guard(EXPR, EXPR)`

### `fallback`


use this value when the parser fails, see [`Parser::fallback`](crate::Parser::fallback)
- `fallback(EXPR)`

### `fallback_with`


call a closure to get the value when the parser fails, see [`Parser::fallback_with`](crate::Parser::fallback_with)
- `fallback_with(EXPR)`

### `fallback_str`


use this string as the value when the parser fails, see [`Parser::fallback_str`](crate::Parser::fallback_str)
- `fallback_str("string")`

### `debug_fallback`


use the `Debug` representation of the type as a fallback
- `debug_fallback`

### `display_fallback`


use the `Display` representation of the type as a fallback
- `display_fallback`

### `format_fallback`


use a custom formatting function as a fallback
- `format_fallback(EXPR)`

### `hide`


hide the parser from the help message, see [`Parser::hide`](crate::Parser::hide)
- `hide`

### `hide_usage`


hide the parser from the usage line, see [`Parser::hide_usage`](crate::Parser::hide_usage)
- `hide_usage`

### `custom_usage`


replace the usage line for this parser, see [`Parser::custom_usage`](crate::Parser::custom_usage)
- `custom_usage(EXPR)`

### `group`


alias for `group_help`, see [`Parser::group_help`](crate::Parser::group_help)
- `group("string")`

### `group_help`


show the parser under a shared help message, see [`Parser::group_help`](crate::Parser::group_help)
- `group_help("string")`

### `comp_help`


set a shorter help description for shell completions, see [`Parser::comp_help`](crate::Parser::comp_help)
- `comp_help("string")`
- `comp_help(EXPR)`

### `help_callback`


replace the help output with text from a callback, see [`Parser::help_callback`](crate::Parser::help_callback)
- `help_callback(EXPR)`

### `help_literal`


replace the help output with a static string, see [`Parser::help_literal`](crate::Parser::help_literal)
- `help_literal("string")`
- `help_literal(EXPR)`

### `or_else`


use another parser when this one fails, see [`Parser::or_else`](crate::Parser::or_else)
- `or_else(EXPR)`

### `or_exit`


replace a parsing failure with a custom exit, see [`Parser::or_exit`](crate::Parser::or_exit)
- `or_exit(EXPR)`

### `then_exit`


exit when the parser succeeds, see [`Parser::then_exit`](crate::Parser::then_exit)
- `then_exit(EXPR)`
- `then_exit::<TYPE>(EXPR)`

### `and_also`


run another parser alongside this one and discard its value, see [`Parser::and_also`](crate::Parser::and_also)
- `and_also(IDENT)`
- `and_also(EXPR)`

### `offset`


return the position of the item in the argument list together with the parsed value, see [`Parser::offset`](crate::Parser::offset)
- `offset`

### `anchor_start`


only accept this parser at the start of the command line, see [`Parser::anchor_start`](crate::Parser::anchor_start)
- `anchor_start`

### `global`


make the parser's items available in every subcommand, see [`Parser::global`](crate::Parser::global)
- `global`

### `boxed`


box the parser to reduce the type size
- `boxed`

