use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    #[bpaf(external(lit_flag))]
    flag: bool,
    #[bpaf(external(lit_item))]
    item: u32,
    #[bpaf(external(lit_style))]
    style: Style,
    #[bpaf(external(lit_set))]
    set: Option<(String, String)>,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
enum Style {
    Intel,
    Att,
}

fn lit_flag() -> impl Parser<Output = bool> {
    literal("flag")
        .short('f')
        .help("literal optional boolean flag")
        .switch()
}

fn lit_item() -> impl Parser<Output = u32> {
    literal("item").req_flag(32).help("literal required flag")
}

fn lit_style() -> impl Parser<Output = Style> {
    literal("style")
        .short('s')
        .flag(Style::Intel, Style::Att)
        .help("literal flag with a value")
}

fn lit_set() -> impl Parser<Output = Option<(String, String)>> {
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
