use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    verbose: bool,
    release: bool,
}

fn options() -> OptionParser<Options> {
    let verbose = short('v')
        .long("verbose")
        .help("Produce verbose output")
        .switch();

    // `switch` is a shortcut for `flag(true, false)`
    let release = long("release")
        .help("Build artifacts in release mode")
        .switch();

    construct!(Options { verbose, release }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
