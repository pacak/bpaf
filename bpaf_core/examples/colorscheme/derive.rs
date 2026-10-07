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

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options, colorscheme(&MY_SCHEME))]
struct Options {
    /// Argument to process
    #[bpaf(short('i'), argument("ARG"))]
    argument: u32,
}

fn main() {
    println!("{:?}", options().run());
}
