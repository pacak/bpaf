use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    feature: String,
}

fn options() -> OptionParser<Options> {
    let feature = short('f')
        .long("feature")
        .help("Feature to enable")
        .argument::<String>("FEAT")
        .last();

    construct!(Options { feature }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
