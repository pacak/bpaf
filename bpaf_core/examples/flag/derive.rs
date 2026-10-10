use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Positive decision
    #[bpaf(flag(Decision::Yes, Decision::No))]
    decision: Decision,

    #[bpaf(external)]
    mode: Mode,
}

#[derive(Debug, Clone)]
enum Decision {
    Yes,
    No,
}

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
enum Mode {
    /// Build in release mode
    Release,
    /// Build in debug mode
    #[bpaf(default)]
    Debug,
}

fn main() {
    println!("{:?}", options().run());
}
