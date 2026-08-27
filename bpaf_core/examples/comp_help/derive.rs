use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Print detailed information about every processed file
    #[bpaf(short, long, comp_help("verbose output"))]
    verbose: bool,

    /// Write the processed results to the given file instead of standard output
    #[bpaf(short, long, argument("FILE"), comp_help("output file"))]
    output: String,
}

fn main() {
    println!("{:?}", options().run());
}
