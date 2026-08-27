use bpaf::*;

fn force() -> impl Parser<Output = ()> {
    long("force")
        .help("Remove without confirmation")
        .req_flag(())
}

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// File to remove
    #[bpaf(short, long, argument("FILE"), and_also(force))]
    file: String,
}

fn main() {
    println!("{:?}", options().run());
}
