use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options, usage("app -i ARG"), fallback_to_usage)]
struct Options {
    /// Argument to process
    #[bpaf(short('i'), argument("ARG"))]
    argument: u32,
}

fn main() {
    println!("{:?}", options().run());
}
