use bpaf::*;

const VERBOSE_HELP: &str = "\u{1B}[12m    \u{1B}[2m-v\u{1B}[0m, \
    \u{1B}[2m--verbose\u{1B}[0m, \u{1B}[2m--loud\u{1B}[0m\tPrint more details";

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Print more details
    #[bpaf(short, long, long("loud"), help_literal(VERBOSE_HELP))]
    verbose: bool,

    /// File to process
    #[bpaf(positional("FILE"))]
    file: String,
}

fn main() {
    println!("{:?}", options().run());
}
