use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Produce verbose output
    #[bpaf(literal("verbose"))]
    verbose: bool,
    /// Intel assembly syntax
    #[bpaf(literal("intel"), flag(Style::Intel, Style::Att))]
    style: Style,
}

#[derive(Debug, Clone)]
enum Style {
    Intel,
    Att,
}

fn main() {
    println!("{:?}", options().run());
}
