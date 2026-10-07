use bpaf::*;

// Given the cargo command is `cargo pretty`.
#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options("pretty"))]
struct Options {
    /// Argument to process
    #[bpaf(argument("ARG"))]
    argument: usize,
}

fn main() {
    println!("{:?}", options().run());
}
