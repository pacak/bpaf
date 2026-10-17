use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    verbose: bool,
    style: Style,
}

#[derive(Debug, Clone)]
enum Style {
    Intel,
    Att,
}

fn options() -> OptionParser<Options> {
    // `switch` is a shortcut for `flag(true, false)`
    let verbose = literal("verbose").switch().help("Produce verbose output");

    // `flag` uses the first value when the literal is present,
    // the second one when it is absent
    let style = literal("intel")
        .help("Intel assembly syntax")
        .flag(Style::Intel, Style::Att);

    construct!(Options { verbose, style }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
