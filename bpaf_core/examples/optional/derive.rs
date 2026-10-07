use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Version to use
    #[bpaf(argument("VERS"), optional)]
    version: Option<usize>,

    /// Feature to enable
    #[bpaf(argument("FEAT"), optional)]
    feature: Option<String>,
}

fn main() {
    println!("{:?}", options().run());
}
