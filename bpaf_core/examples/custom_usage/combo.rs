use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    binary: Option<String>,
    package: Option<String>,
}

fn options() -> OptionParser<Options> {
    let binary = short('b')
        .long("binary")
        .help("Binary to run")
        .argument::<String>("BIN")
        .optional()
        .custom_usage("--binary=BINARY");

    let package = short('p')
        .long("package")
        .help("Package to check")
        .argument::<String>("PACKAGE")
        .optional();

    construct!(Options { binary, package }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
