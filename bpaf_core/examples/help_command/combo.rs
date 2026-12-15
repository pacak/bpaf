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
    Add(Vec<String>),
    Remove(Vec<String>),
}

fn files() -> impl Parser<Output = Vec<String>> {
    positional::<String>("FILE")
        .help("File to process")
        .some("Need at least one file")
}

fn options() -> OptionParser<Options> {
    let verbose = short('v')
        .long("verbose")
        .help("Produce verbose output")
        .switch();

    let add = files()
        .to_options()
        .descr("Add files to the index")
        .command("add")
        .short('a')
        .help("Add files")
        .map(Action::Add);

    let remove = files()
        .to_options()
        .descr("Remove files from the index")
        .command("remove")
        .long("rm")
        .help("Remove files")
        .map(Action::Remove);

    let help_cmd = help::command();
    let action = construct!([add, remove, help_cmd]);

    construct!(Options { verbose, action }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
