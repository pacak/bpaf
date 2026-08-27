use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options, or_else(version))]
struct Options {
    /// Number to process
    #[bpaf(argument::<u32>("N"))]
    number: u32,
}

fn version() -> impl Parser<Output = Options> {
    long("version")
        .help("Print version information")
        .req_flag(())
        .hide_usage()
        .then_exit(|_| Exit::success("Current version is 1.0, compiled from commit deadbeef"))
}

fn main() {
    println!("{:?}", options().run());
}
