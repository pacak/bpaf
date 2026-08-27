use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    verbose: bool,
    file: String,
}

const VERBOSE_HELP: &str = "\u{1B}[12m    \u{1B}[2m-v\u{1B}[0m, \
    \u{1B}[2m--verbose\u{1B}[0m, \u{1B}[2m--loud\u{1B}[0m\tPrint more details";

fn options() -> OptionParser<Options> {
    let verbose = short('v')
        .long("verbose")
        .long("loud")
        .help("Print more details")
        .switch()
        .help_literal(VERBOSE_HELP);

    let file = positional::<String>("FILE").help("File to process");

    construct!(Options { verbose, file }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
