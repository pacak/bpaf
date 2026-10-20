use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// literal optional boolean flag
    #[bpaf(literal("flag"), short('f'))]
    flag: bool,
    /// literal required flag
    #[bpaf(literal("item"), req_flag(32))]
    item: u32,
    /// literal flag with a value
    #[bpaf(literal("style"), short('s'), flag(Style::Intel, Style::Att))]
    style: Style,
    #[bpaf(external(set))]
    set: Option<(String, String)>,
}

#[derive(Debug, Clone)]
enum Style {
    Intel,
    Att,
}

fn set() -> impl Parser<Output = Option<(String, String)>> {
    let key = positional::<String>("KEY").help("Key to set");
    let val = positional::<String>("VAL").help("Value to set");
    literal("set")
        .help("Set a key-value pair")
        .nest(construct!(key, val))
        .optional()
}

fn main() {
    println!("{:?}", options().run());
}
