use bpaf::vault::Storage;
use bpaf::*;

key!(Limit: u32);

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

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Value limit
    #[bpaf(argument("N"), fallback(100), vault(set_limit))]
    limit: u32,

    /// Checked value
    #[bpaf(argument("N"), vault(check_limit))]
    value: u32,
}

fn main() {
    println!("{:?}", options().run());
}
