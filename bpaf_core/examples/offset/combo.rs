use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    number: (Option<u32>, usize),
    files: Vec<String>,
}

fn options() -> OptionParser<Options> {
    let number = long("number")
        .help("Number to use")
        .argument::<usize>("N")
        .fallback(1)
        .offset();

    let files = positional::<String>("FILE").help("Files to process").many();

    construct!(Options { number, files }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
