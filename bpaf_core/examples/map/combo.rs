use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    number: u32,
}

fn options() -> OptionParser<Options> {
    let number = long("number")
        .help("Number to double")
        .argument::<u32>("N")
        .map(|x| x * 2);

    construct!(Options { number }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
