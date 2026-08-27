use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    verbose: bool,
    action: Action,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
enum Action {
    Add { file: String },
    Remove { file: String },
}

fn options() -> OptionParser<Options> {
    let verbose = short('v')
        .long("verbose")
        .help("Produce verbose output")
        .switch()
        .global();

    let add = positional::<String>("FILE")
        .help("File to add")
        .to_options()
        .descr("Add a file")
        .command("add")
        .map(|file| Action::Add { file });

    let remove = positional::<String>("FILE")
        .help("File to remove")
        .to_options()
        .descr("Remove a file")
        .command("remove")
        .map(|file| Action::Remove { file });

    let action = add.or_else(remove);

    construct!(Options { verbose, action }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
