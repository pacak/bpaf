use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Help for argument alpha
    #[bpaf(positional("ALPHA"), non_strict)]
    alpha: u32,
    /// Help for argument beta
    #[bpaf(positional("BETA"))]
    beta: String,
}

fn main() {
    println!("{:?}", options().run());
}
