use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    number: u32,
}

const DLC_NEEDED: &str = "Values greater than 10 are only available in the DLC pack!";

fn options() -> OptionParser<Options> {
    let number = long("number")
        .help("Number to process")
        .argument::<u32>("N")
        .guard(|n| *n <= 10, DLC_NEEDED);

    construct!(Options { number }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
