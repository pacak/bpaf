use bpaf::*;

fn read_number(input: String) -> Result<u32, String> {
    let value = input.parse::<u32>().map_err(|err| err.to_string())?;
    if value > 100 {
        Err(format!("{value} is too big, use a value up to 100"))
    } else {
        Ok(value * 2)
    }
}

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Number to double
    #[bpaf(argument::<String>("N"), parse(read_number))]
    number: u32,
}

fn main() {
    println!("{:?}", options().run());
}
