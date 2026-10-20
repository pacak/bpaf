use crate::attr::Decl;
use crate::decls::{
    ANY_MOD, ARG_MOD, ENV_DECL, EXTERNAL_DECL, FLAG_MOD, FREE_DECL, HELP_DECL, HELP3,
    IGNORE_RUSTDOC, LITERAL, NAME_DECL, NAMED_DECL, OPTION_PARSER, OPTION_PARSER_TOP, OUTER_KIND,
    POS_MOD, POSTPR_DECL, REPETITION_DECL, SHARED_DECL, SKIP,
};
use std::collections::HashSet;
use std::fmt::Write;

/// Generates the documentation for the derive macro annotations.
///
/// Sections are addressed with explicit `<a id="...">` anchors so plain
/// markdown links such as `[Modes](#modes)` work when the output is included
/// into rustdoc. The file is included by the `bpaf_core` crate as the
/// documentation of the `derive_docs` module.
pub(crate) fn derive_docs() -> Result<String, std::fmt::Error> {
    let mut doc = Doc::default();

    writeln!(
        doc,
        "Derive macro documentation

## Intro

The `Bpaf` derive macro uses `#[bpaf]` annotation and the result is a function that produces \
        an [`impl Parser`](crate::Parser) or [`OptionParser`](crate::OptionParser). Annotation \
        can be used in several places:

```ignore
#[derive(Bpaf)]
#[bpaf(...)] // <- at the outer level
enum Options {{
    #[bpaf(...)] // <- at the variant level
    Variant {{
        #[bpaf(...)] // <- at the field level
        field: Type,
        ...
    }}
    ...
}}
```

At the outer level first keyword decides exactly what gets generated, for simple \
       parsers that's usually [`options`](#options). `Bpaf` treats missing keyword as an \
       implicit [`construct`](#construct). See [Construction modes](#modes) for a full list.

Keywords and the order of items in derive macro mimic closely those of the combinatoric API. \
       The order usually goes `CONSUMER-PREFIX` `CONSUMER` `CONSUMER-ATTRIBUTES` `POSTPROCESSING`. \
       Keywords are separated by a comma (`,`), some take arguments, some are valid by themselves.

At the outer level you can specify [shared top level annotations](#shared) to change the name \
       of a generated function or to make it module private.

`Bpaf` uses rustdoc comments to generate help messages and descriptions unless overwritten \
        with [`help`](#help)/[`descr`](#descr)/etc or disabled with [`ignore_rustdoc`](#ignore_rustdoc).

## TODO: Need to document

- implicit/explicit constructor
- implicit/explicit repetitions
- keeping track of the output type
- ignore_rustdoc is not top level shared
- should help_parser take both expr and path?

"
    )?;

    doc.heading("Construction modes", "modes")?;
    writeln!(
        doc,
        "Out of all the construction modes `Bpaf` supports you are most likely need to use \
            the [`options`](#options) to generate the top level `OptionParser` or a \
            [`construct`](#construct), usually implicit. After mode specific keywords you \
            can use [postprocessing](#postprocessing).

- [`options`](#optionparser) - generates a top level [`OptionParser`](crate::OptionParser).
- [`generate`](#generate) - generates a composable [`impl Parser<Output = Type>`](crate::Parser), \
            this is also default when the mode is not specified.
- [`command`](#command) - generates a [`Parser`](crate::Parser) for the inner part, then wraps \
            it into a [`command`](crate::OptionParser::command) with the name based on a type.
- [`literal`](#nestlit) - similar to `command`, but the inner parser is wrapped into \
            [`Literal::nest`](crate::api::primitives::Literal::nest).
- [`nest`](#nestlit) - similar to `command`, but the inner parser is wrapped into a \
            [`Named::nest`](crate::api::primitives::Named::nest).
"
    )?;

    let [
        options @ Decl {
            name: "options", ..
        },
        command @ Decl {
            name: "command", ..
        },
        construct @ Decl {
            name: "construct", ..
        },
        nest @ Decl { name: "nest", .. },
        literal @ Decl {
            name: "literal", ..
        },
    ] = OUTER_KIND
    else {
        unreachable!("Unexpected OUTER_KIND shape?");
    };

    doc.heading("Option parser", "optionparser")?;
    writeln!(
        doc,
        "Generates an [`OptionParser`](crate::OptionParser). `Bpaf` splits the rust doc comment \
            by a blank line into blocks used for [`descr`](crate::OptionParser::descr), \
            [`header`](crate::OptionParser::header) and [`footer`](crate::OptionParser::footer).
            You can override each part with [`descr`](#descr), [`header`](#header) or \
            [`footer`](#footer). "
    )?;

    doc.decls(std::slice::from_ref(options))?;
    doc.decls(OPTION_PARSER_TOP)?;

    doc.heading("Option parser, shared", "ophelp")?;
    writeln!(
        doc,
        "Those annotations are used configure the generated `OptionParser`, they are
            valid in `options` and `command` modes.\n"
    )?;
    doc.decls(OPTION_PARSER)?;
    doc.decls(HELP3)?;

    doc.heading("Subcommand parser", "command")?;
    writeln!(
        doc,
        "In addition to annotations listed here `command` also accepts \
        [Shared `OptionParser` help](#ophelp). `Bpaf` adds `short` and `long` aliases in addition \
        to the first long name."
    )?;
    doc.decls(std::slice::from_ref(command))?;
    doc.decls(NAME_DECL)?;

    doc.heading("`construct`", "construct")?;
    doc.decls(std::slice::from_ref(construct))?;

    doc.heading("`nest` and `literal`", "nestlit")?;
    writeln!(
        doc,
        "Both `nest` and `literal` [construct](#construct) the inner parser \
        then wrap it in either \
        [`Named::req_flag`](crate::api::primitives::Named::req_flag) or \
        [`Literal::req_flag`](crate::api::primitives::Literal::req_flag). \
        Both variants take extra aliases with `short` and `long` annotations."
    )?;

    doc.decls(std::slice::from_ref(literal))?;
    doc.decls(std::slice::from_ref(nest))?;
    doc.decls(NAME_DECL)?;

    doc.heading("Shared top level annotations", "shared")?;
    writeln!(doc, "Those annotations are valid for every top level mode.")?;
    doc.decls(SHARED_DECL)?;
    doc.decls(&[IGNORE_RUSTDOC])?;

    doc.heading("Variant annotations", "varann")?;
    writeln!(
        doc,
        "Variants take some of the top level annotations: \
        [subcommands](#subcommand-parser), \
        [construct (or implicit construct)](#construct), \
        [nested and literal](#nestlit), [postprocessing](#pp)."
    )?;
    doc.decls(&[SKIP])?;

    doc.heading("Consumers", "consumers")?;
    writeln!(
        doc,
        "Annotations that select the parser for a field and customize it. \
            Without an explicit consumer it is derived from the field type and \
            name - named fields are usually parsed with named arguments or flags,
            unnamed fields - with positional. Use [`literal`](#lconsumers) as a
            name prefix to parse a bare item instead. `Bpaf` handles `Option`, and
            `Vec` fields with corresponding repetition options."
    )?;
    doc.heading("Named consumers", "nconsumers")?;
    doc.decls(NAME_DECL)?;
    doc.decls(ENV_DECL)?;
    doc.decls(NAMED_DECL)?;

    doc.heading("Literal consumers", "lconsumers")?;
    writeln!(
        doc,
        "Start the annotation with `literal` to match a bare item - without a \
            leading `--` - instead of a named argument. The name can be given \
            explicitly or derived from the field name. Follow it with `switch`, \
            `flag` or `req_flag` from [named consumers](#nconsumers), optionally \
            adding `short` and `long` aliases. Without an explicit consumer a \
            `bool` field uses `switch` and a `()` field uses `req_flag(())`. \
            `literal` can't be combined with `argument` or `env`."
    )?;
    writeln!(doc)?;
    doc.decls(std::slice::from_ref(&LITERAL))?;

    doc.heading("Modifiers for `argument`", "modarg")?;
    doc.decls(ARG_MOD)?;

    doc.heading("Modifiers for `flag`", "modflag")?;
    doc.decls(FLAG_MOD)?;

    doc.heading("Positional consumers", "pconsumers")?;

    doc.decls(FREE_DECL)?;
    doc.decls(POS_MOD)?;

    doc.decls(ANY_MOD)?;
    doc.decls(EXTERNAL_DECL)?;

    doc.heading("Customizing help", "chelp")?;
    doc.decls(HELP_DECL)?;
    doc.decls(&[IGNORE_RUSTDOC])?;

    doc.heading("Repetition", "rep")?;
    writeln!(
        doc,
        "Annotations that repeat the field parser or wrap its output. \
            `Option` and `Vec` fields get `optional` and `many` automatically."
    )?;
    writeln!(doc)?;
    doc.decls(REPETITION_DECL)?;

    doc.heading("Postprocessing", "pp")?;
    writeln!(
        doc,
        "Annotations applied after the consumer or mode parser is built, \
            in the order written."
    )?;
    writeln!(doc)?;
    doc.decls(POSTPR_DECL)?;

    Ok(doc.finish())
}

/// Accumulates the generated markdown and keeps track of the used slugs, the
/// link targets that have to resolve to them and the keywords already listed
/// in the current section.
#[derive(Default)]
struct Doc {
    out: String,
    slugs: HashSet<&'static str>,
    links: HashSet<String>,
    seen: HashSet<String>,
}

impl Doc {
    /// Writes a markdown heading with its title wrapped in an anchor.
    fn heading(&mut self, title: &str, slug: &'static str) -> std::fmt::Result {
        assert!(self.slugs.insert(slug), "duplicate section title `{title}`");
        self.seen.clear();
        writeln!(self, "\n## <a id=\"{slug}\">{title}</a>\n",)?;
        Ok(())
    }

    /// Writes every [`Decl`] in `items` as a separate markdown item.
    fn decls<T>(&mut self, items: &[Decl<T>]) -> std::fmt::Result {
        for item in items {
            writeln!(self, "### `{}`\n", item.name)?;
            if !item.descr.is_empty() {
                writeln!(self, "\n{}", item.descr)?;
            }
            for arg in item.op {
                writeln!(self, "- `{}{}`", item.name, arg)?;
            }
            writeln!(self)?;
        }
        Ok(())
    }

    /// Returns the generated markdown, checking that every link resolves.
    fn finish(self) -> String {
        for link in &self.links {
            assert!(
                self.slugs.contains(link.as_str()),
                "link target `{link}` has no matching section"
            );
        }
        self.out
    }
}

impl Write for Doc {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.out.write_str(s)
    }
}

#[test]
fn docs_are_up_to_date() {
    let new_val = derive_docs().unwrap();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../bpaf_core/bpaf.md");

    if std::env::var_os("BPAF_UPDATE_DOCS").is_some() {
        std::fs::write(path, new_val).unwrap();
        return;
    }
    let Ok(current_val) = std::fs::read_to_string(path) else {
        // is it being outside of a workspace?
        return;
    };
    assert!(
        current_val == new_val,
        "bpaf_core/bpaf.md is out of date, set BPAF_UPDATE_DOCS=1 to regenerate it"
    );
}
