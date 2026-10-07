use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    argument: usize,
}

fn options() -> OptionParser<Options> {
    let argument = long("argument")
        .help("Argument to process")
        .argument::<usize>("ARG");

    // Given the cargo command is `cargo pretty`.
    cargo_helper("pretty", construct!(Options { argument })).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
