use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    agree: (),
    style: Style,
}

#[derive(Debug, Clone)]
enum Style {
    Intel,
    Att,
    Llvm,
}

fn options() -> OptionParser<Options> {
    let agree = long("agree")
        .help("You must agree to perform the action")
        .req_flag(());

    let intel = long("intel")
        .help("Show assembly using Intel style")
        .req_flag(Style::Intel);
    let att = long("att")
        .help("Show assembly using AT&T style")
        .req_flag(Style::Att);
    let llvm = long("llvm").help("Show llvm-ir").req_flag(Style::Llvm);
    let style = construct!([intel, att, llvm]);

    construct!(Options { agree, style }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
