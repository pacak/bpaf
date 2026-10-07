use std::collections::BTreeSet;

use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    arguments: BTreeSet<u32>,
    switches: BTreeSet<bool>,
}

fn options() -> OptionParser<Options> {
    let arguments = long("argument")
        .help("Argument to process")
        .argument::<u32>("ARG")
        .collect();

    let switches = long("switch").help("Some switch").switch().collect();

    construct!(Options {
        arguments,
        switches
    })
    .to_options()
}

fn main() {
    println!("{:?}", options().run());
}
