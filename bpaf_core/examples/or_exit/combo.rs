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
        .fallback(0)
        .or_exit(|error| Exit::failure(format!("error: {}", error.to_string().trim_end())));

    construct!(Options { number }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
