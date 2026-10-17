use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    #[bpaf(external)]
    set: Set,
}

/// Set a key-value pair
#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(literal("set"))]
struct Set {
    /// Key to set
    #[bpaf(positional("KEY"))]
    key: String,
    /// Value to set
    #[bpaf(positional("VAL"))]
    val: String,
}

fn main() {
    println!("{:?}", options().run());
}
