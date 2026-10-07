use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Argument to process
    #[bpaf(short('i'), argument("ARG"))]
    argument: u32,
}

fn main() {
    println!("{:?}", options().run());
}
