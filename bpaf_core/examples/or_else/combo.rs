use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    desert: Desert,
}

#[derive(Debug, Clone)]
enum Desert {
    Apple,
    Banana,
    Orange,
}

fn options() -> OptionParser<Options> {
    let apple = long("apple").help("Pick an apple").req_flag(Desert::Apple);
    let banana = long("banana")
        .help("Pick a banana")
        .req_flag(Desert::Banana);
    let orange = long("orange")
        .help("Pick an orange")
        .req_flag(Desert::Orange);

    // Equivalent to `construct!([apple, banana, orange])`
    let desert = apple.or_else(banana).or_else(orange);

    construct!(Options { desert }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
