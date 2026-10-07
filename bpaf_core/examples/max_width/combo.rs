use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    argument: u32,
}

fn options() -> OptionParser<Options> {
    let argument = short('i')
        .help("A very long help message that wraps into multiple lines")
        .argument::<u32>("ARG");

    construct!(Options { argument }).to_options().max_width(40)
}

fn main() {
    println!("{:?}", options().run());
}
