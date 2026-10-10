use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// You must agree to perform the action
    // `bpaf` parses `()` fields as `req_flag`, the field
    // above generates `long("agree").req_flag(())`
    agree: (),

    #[bpaf(external)]
    style: Style,
}

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
enum Style {
    /// Show assembly using Intel style
    Intel,
    /// Show assembly using AT&T style
    Att,
    /// Show llvm-ir
    Llvm,
}

fn main() {
    println!("{:?}", options().run());
}
