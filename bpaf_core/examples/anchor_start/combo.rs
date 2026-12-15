use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    verbose: bool,
    file: String,
}

fn options() -> OptionParser<Options> {
    let verbose = long("verbose")
        .help("Print more details")
        .switch()
        .anchor_start();

    let file = positional::<String>("FILE").help("File to process");

    construct!(Options { verbose, file }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
