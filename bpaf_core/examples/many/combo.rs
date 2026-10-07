use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    features: Vec<String>,
}

fn options() -> OptionParser<Options> {
    let features = short('f')
        .long("feature")
        .help("Features to enable")
        .argument::<String>("FEAT")
        .many();

    construct!(Options { features }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
