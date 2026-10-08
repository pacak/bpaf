use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    name: String,
    age: usize,
}

fn options() -> OptionParser<Options> {
    let name = short('n')
        .long("name")
        .help("Specify user name")
        // The target type can be specified explicitly for as long as it
        // implements `FromStr`
        .argument::<String>("NAME");

    let age = long("age")
        .help("Specify user age")
        // Often the compiler figures the target type out from the context,
        // here `age` is going to be `usize`
        .argument("AGE")
        .fallback(18)
        .display_fallback();

    construct!(Options { name, age }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
