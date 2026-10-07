use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    argument: u32,
}

fn options() -> OptionParser<Options> {
    let argument = short('i')
        .argument::<u32>("ARG")
        .help("Argument to process");

    construct!(Options { argument })
        .to_options()
        .usage("app -i ARG")
        .fallback_to_usage()
}

fn main() {
    println!("{:?}", options().run());
}
