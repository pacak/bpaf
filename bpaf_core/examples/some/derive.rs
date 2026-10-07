use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// File to process
    #[bpaf(positional("FILE"), some("Need at least one file to process"))]
    files: Vec<String>,
}

fn main() {
    println!("{:?}", options().run());
}
