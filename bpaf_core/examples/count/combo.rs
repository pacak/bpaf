use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    verbosity: usize,
}

fn options() -> OptionParser<Options> {
    let verbosity = short('v')
        .long("verbose")
        .help("Increase the verbosity level")
        .req_flag(())
        .count();

    construct!(Options { verbosity }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
