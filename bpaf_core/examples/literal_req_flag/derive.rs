use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    #[bpaf(external(lit_agree))]
    agree: (),
    #[bpaf(external)]
    style: Style,
}

fn lit_agree() -> impl Parser<Output = ()> {
    literal("agree")
        .help("You must agree to perform the action")
        .req_flag(())
}

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
enum Style {
    /// Show assembly using Intel style
    #[bpaf(literal("intel"))]
    Intel,
    /// Show assembly using AT&T style
    #[bpaf(literal("att"))]
    Att,
    /// Show llvm-ir
    #[bpaf(literal("llvm"))]
    Llvm,
}

fn main() {
    println!("{:?}", options().run());
}
