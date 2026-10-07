use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    files: Vec<String>,
}

fn options() -> OptionParser<Options> {
    let files = positional::<String>("FILE")
        .help("File to process")
        .some("Need at least one file to process");

    construct!(Options { files }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
