use bpaf::help::Colorscheme;
use bpaf::*;

const MY_SCHEME: Colorscheme = Colorscheme {
    text: "\x1b[0m",
    emphasis: "\x1b[1m",
    literal: "\x1b[1;32m",
    metavar: "\x1b[1;34m",
    header: "\x1b[1;36m",
    valid: "\x1b[1;32m",
    invalid: "\x1b[1;31m",
};

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    argument: u32,
}

fn options() -> OptionParser<Options> {
    let argument = short('i')
        .argument::<u32>("ARG")
        .help("Argument to process");

    construct!(Options { argument })
        .to_options()
        .colorscheme(&MY_SCHEME)
}

fn main() {
    println!("{:?}", options().run());
}
