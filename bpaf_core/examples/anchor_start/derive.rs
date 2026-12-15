use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Print more details
    #[bpaf(switch, anchor_start)]
    verbose: bool,

    /// File to process
    #[bpaf(positional("FILE"))]
    file: String,
}

fn main() {
    println!("{:?}", options().run());
}
