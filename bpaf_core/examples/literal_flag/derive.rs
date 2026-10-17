use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    #[bpaf(external(lit_verbose))]
    verbose: bool,
    #[bpaf(external(lit_style))]
    style: Style,
}

#[derive(Debug, Clone)]
enum Style {
    Intel,
    Att,
}

fn lit_verbose() -> impl Parser<Output = bool> {
    literal("verbose").switch().help("Produce verbose output")
}

fn lit_style() -> impl Parser<Output = Style> {
    literal("style")
        .help("Assembly syntax")
        .flag(Style::Intel, Style::Att)
}

fn main() {
    println!("{:?}", options().run());
}
