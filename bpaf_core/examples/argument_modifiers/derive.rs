use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Package to use
    #[bpaf(short, long, argument("SPEC"), adjacent)]
    package: String,

    /// Number to process
    #[bpaf(argument("N"), negative_lit)]
    num: i32,

    /// Output file, `-` for stdout
    #[bpaf(short, long, argument("OUTPUT"), on_missing_value(|| Ok(String::from("-"))))]
    output: String,
}

fn main() {
    println!("{:?}", options().run());
}
