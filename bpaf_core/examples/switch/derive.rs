use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Produce verbose output
    #[bpaf(short, long)]
    verbose: bool,

    /// Build artifacts in release mode
    // `bpaf` uses `switch` for `bool` fields by default,
    // the annotation is optional
    #[bpaf(switch)]
    release: bool,
}

fn main() {
    println!("{:?}", options().run());
}
