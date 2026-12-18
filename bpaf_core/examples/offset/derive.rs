use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Number to use
    #[bpaf(argument("N"), fallback(1), offset)]
    number: (Option<u32>, usize),

    /// Files to process
    #[bpaf(positional("FILE"))]
    files: Vec<String>,
}

fn main() {
    println!("{:?}", options().run());
}
