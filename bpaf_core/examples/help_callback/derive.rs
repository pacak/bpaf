use bpaf::help::custom::{HelpItems, Section};
use bpaf::*;
use std::fmt::Write;

fn render_help(items: HelpItems) -> String {
    let mut out = String::new();
    let _ = write!(&mut out, "{}", Section("Configuration"));
    for item in items {
        let _ = writeln!(&mut out, "{item}");
    }
    out
}

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options, help_callback(render_help))]
struct Options {
    /// Print more details
    #[bpaf(short, long)]
    verbose: bool,

    /// File to process
    #[bpaf(positional("FILE"))]
    file: String,
}

fn main() {
    println!("{:?}", options().run());
}
