use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    config: String,
}

fn from_env() -> Result<String, String> {
    std::env::var("APP_CONFIG").map_err(|_| String::from("APP_CONFIG is not set"))
}

fn options() -> OptionParser<Options> {
    let config = long("config")
        .help("Path to the config file")
        .argument::<String>("PATH")
        .fallback_with(from_env);

    construct!(Options { config }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
