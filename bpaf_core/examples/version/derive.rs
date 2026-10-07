use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options, version("3.1415"))]
struct Options {
    /// Argument to process
    #[bpaf(short('i'), argument("ARG"))]
    argument: u32,
}

fn main() {
    println!("{:?}", options().run());
}
