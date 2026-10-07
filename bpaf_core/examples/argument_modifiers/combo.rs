use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    package: String,
    num: i32,
    output: String,
}

fn options() -> OptionParser<Options> {
    // The value must be attached to the name with `=`
    let package = short('p')
        .long("package")
        .help("Package to use")
        .argument::<String>("SPEC")
        .adjacent();

    // Accept values that start with `-`
    let num = long("num")
        .help("Number to process")
        .argument::<i32>("N")
        .negative_lit();

    // `--output` without a value falls back to `-`
    let output = short('o')
        .long("output")
        .help("Output file, `-` for stdout")
        .argument::<String>("OUTPUT")
        .on_missing_value(|| Ok(String::from("-")));

    construct!(Options {
        package,
        num,
        output
    })
    .to_options()
}

fn main() {
    println!("{:?}", options().run());
}
