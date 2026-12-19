use bpaf::vault::Storage;
use bpaf::*;

key!(Limit: u32);

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    limit: u32,
    value: u32,
}

fn set_limit(storage: &mut Storage, limit: u32) -> Result<u32, &'static str> {
    storage.set::<Limit>(limit);
    Ok(limit)
}

fn check_limit(storage: &mut Storage, value: u32) -> Result<u32, &'static str> {
    let limit = storage.get::<Limit>().copied().unwrap_or(100);
    if value > limit {
        Err("value exceeds the limit")
    } else {
        Ok(value)
    }
}

fn options() -> OptionParser<Options> {
    let limit = long("limit")
        .help("Value limit")
        .argument::<u32>("N")
        .fallback(100)
        .vault(set_limit);

    let value = long("value")
        .help("Checked value")
        .argument::<u32>("N")
        .vault(check_limit);

    construct!(Options { limit, value }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
