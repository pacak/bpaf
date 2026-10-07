use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Features to enable
    #[bpaf(short, long, argument("FEAT"), many)]
    features: Vec<String>,
}

fn main() {
    println!("{:?}", options().run());
}
