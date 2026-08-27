use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    number: u32,
}

fn options() -> OptionParser<Options> {
    let number = long("number")
        .help("Number to process")
        .argument::<u32>("N")
        .map(|number| Options { number });

    let version = long("version")
        .help("Print version information")
        .req_flag(())
        .hide_usage()
        .then_exit(|_| Exit::success("Current version is 1.0, compiled from commit deadbeef"));

    // construct!([number, version]).to_options() // <- this also works
    number.or_else(version).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
