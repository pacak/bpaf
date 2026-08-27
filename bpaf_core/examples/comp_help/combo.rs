use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    verbose: bool,
    output: String,
}

fn options() -> OptionParser<Options> {
    let verbose = short('v')
        .long("verbose")
        .help("Print detailed information about every processed file")
        .switch()
        .comp_help("verbose output");

    let output = short('o')
        .long("output")
        .help("Write the processed results to the given file instead of standard output")
        .argument::<String>("FILE")
        .comp_help("output file");

    construct!(Options { verbose, output }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
