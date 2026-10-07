use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    number: u32,
}

fn read_number(input: String) -> Result<u32, String> {
    let value = input.parse::<u32>().map_err(|err| err.to_string())?;
    if value > 100 {
        Err(format!("{value} is too big, use a value up to 100"))
    } else {
        Ok(value * 2)
    }
}

fn options() -> OptionParser<Options> {
    // Unlike `map`, `parse` can reject the value with a custom error
    let number = long("number")
        .help("Number to double")
        .argument::<String>("N")
        .parse(read_number);

    construct!(Options { number }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
