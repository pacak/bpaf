use bpaf::help::custom::{HelpItems, Section};
use bpaf::*;
use std::fmt::Write;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    verbose: bool,
    file: String,
}

fn render_help(items: HelpItems) -> String {
    let mut out = String::new();
    let _ = write!(&mut out, "{}", Section("Configuration"));
    for item in items {
        let _ = writeln!(&mut out, "{item}");
    }
    out
}

fn options() -> OptionParser<Options> {
    let verbose = short('v')
        .long("verbose")
        .help("Print more details")
        .switch();

    let file = positional::<String>("FILE").help("File to process");

    construct!(Options { verbose, file })
        .help_callback(render_help)
        .to_options()
}

fn main() {
    println!("{:?}", options().run());
}
