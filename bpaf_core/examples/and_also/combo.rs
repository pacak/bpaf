use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    file: String,
}

fn options() -> OptionParser<Options> {
    let file = short('f')
        .long("file")
        .help("File to remove")
        .argument::<String>("FILE");

    let force = long("force")
        .help("Remove without confirmation")
        .req_flag(());

    // `--force` is required, but its result is discarded
    let file = file.and_also(force);

    construct!(Options { file }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
