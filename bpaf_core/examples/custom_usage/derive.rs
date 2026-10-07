use bpaf::*;

const BINARY_USAGE: &str = "--binary=BINARY";

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Binary to run
    #[bpaf(short, long, argument("BIN"), optional, custom_usage(BINARY_USAGE))]
    binary: Option<String>,

    /// Package to check
    #[bpaf(short, long, argument("PACKAGE"), optional)]
    package: Option<String>,
}

fn main() {
    println!("{:?}", options().run());
}
