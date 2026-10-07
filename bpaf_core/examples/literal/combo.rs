use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    flag: bool,
    item: u32,
    style: Style,
    set: Option<(String, String)>,
}

#[derive(Debug, Clone)]
enum Style {
    Intel,
    Att,
}

fn options() -> OptionParser<Options> {
    let flag = literal("flag")
        .short('f')
        .help("literal optional boolean flag")
        .switch();

    let item = literal("item").req_flag(32).help("literal required flag");

    let style = literal("style")
        .short('s')
        .flag(Style::Intel, Style::Att)
        .help("literal flag with a value");

    // `nest` runs the inner parser after consuming the matching literal
    let key = positional::<String>("KEY").help("Key to set");
    let val = positional::<String>("VAL").help("Value to set");
    let set = literal("set")
        .help("Set a key-value pair")
        .nest(construct!(key, val))
        .optional();

    construct!(Options {
        flag,
        item,
        style,
        set
    })
    .to_options()
}

fn main() {
    println!("{:?}", options().run());
}
