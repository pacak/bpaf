use bpaf::*;
use std::path::PathBuf;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    groups: Vec<Vec<PathBuf>>,
    files: Vec<PathBuf>,
}

fn group() -> impl Parser<Output = Vec<PathBuf>> {
    let files = positional("FILE").help("File in a group").many();

    let end = long("end-group")
        .help("End a group of files")
        .req_flag(())
        .then_exit(|_| Exit::current_parser(()))
        .optional()
        .map(|_| ());

    long("start-group")
        .help("Start a group of files")
        .nest(files.and_also(end))
}

fn options() -> OptionParser<Options> {
    let groups = group().many();
    let files = positional("FILE").help("File outside a group").many();

    construct!(Options { groups, files }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
