use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Feature to enable
    #[bpaf(short, long, argument("FEAT"), last)]
    feature: String,
}

fn main() {
    println!("{:?}", options().run());
}
