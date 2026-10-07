use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Enable debug mode
    #[bpaf(switch, hide)]
    debug: bool,

    /// Secret value
    #[bpaf(argument("VAL"), hide_usage)]
    secret: String,
}

fn main() {
    println!("{:?}", options().run());
}
