use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    action: Action,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
enum Action {
    Copy { file: String },
    Remove { file: String },
}

fn options() -> OptionParser<Options> {
    let file = positional::<String>("FILE")
        .help("File to process")
        .into_rc();

    let copy = file
        .clone() // <- `file` is a parser that can be cloned
        .to_options()
        .descr("Copy a file")
        .command("copy")
        .map(|file| Action::Copy { file });

    let remove = file
        .to_options()
        .descr("Remove a file")
        .command("remove")
        .map(|file| Action::Remove { file });

    let action = copy.or_else(remove);

    construct!(Options { action }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
