use bpaf::*;

fn from_env() -> Result<String, String> {
    std::env::var("APP_CONFIG").map_err(|_| String::from("APP_CONFIG is not set"))
}

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Path to the config file
    #[bpaf(argument("PATH"), fallback_with(from_env))]
    config: String,
}

fn main() {
    println!("{:?}", options().run());
}
