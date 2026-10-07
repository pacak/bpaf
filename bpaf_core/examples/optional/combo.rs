use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    version: Option<usize>,
    feature: Option<String>,
}

fn options() -> OptionParser<Options> {
    let version = long("version")
        .help("Version to use")
        .argument::<usize>("VERS")
        .optional();

    let feature = long("feature")
        .help("Feature to enable")
        .argument::<String>("FEAT")
        .optional();

    construct!(Options { version, feature }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
