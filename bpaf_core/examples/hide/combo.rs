use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    debug: bool,
    secret: String,
}

fn options() -> OptionParser<Options> {
    // `hide` removes the item from the help output completely
    let debug = long("debug").help("Enable debug mode").switch().hide();

    // `hide_usage` keeps the item in the options list
    let secret = long("secret")
        .help("Secret value")
        .argument::<String>("VAL")
        .hide_usage();

    construct!(Options { debug, secret }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
