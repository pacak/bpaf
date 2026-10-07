use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    argument: u32,
}

fn options() -> OptionParser<Options> {
    let argument = short('i')
        .argument::<u32>("ARG")
        .help("Argument to process");

    construct!(Options { argument })
        .to_options()
        .descr("Short description of the program")
        .header("This text goes before the options list.\n\nIt can contain multiple blocks.")
        .footer("This text goes after the options list")
}

fn main() {
    println!("{:?}", options().run());
}
