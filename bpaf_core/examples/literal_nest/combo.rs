use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    set: (String, String),
}

fn options() -> OptionParser<Options> {
    let key = positional::<String>("KEY").help("Key to set");
    let val = positional::<String>("VAL").help("Value to set");

    // `set` acts as a trigger for the nested parser
    let set = literal("set")
        .help("Set a key-value pair")
        .nest(construct!(key, val));

    construct!(Options { set }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
