use std::collections::BTreeSet;

use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Argument to process
    #[bpaf(long("argument"), argument::<u32>("ARG"), collect)]
    arguments: BTreeSet<u32>,

    /// Some switch
    #[bpaf(long("switch"), switch, collect)]
    switches: BTreeSet<bool>,
}

fn main() {
    println!("{:?}", options().run());
}
