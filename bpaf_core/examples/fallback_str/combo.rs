use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    jobs: usize,
    level: String,
}

fn options() -> OptionParser<Options> {
    let jobs = long("jobs")
        .help("Number of parallel jobs")
        .argument::<usize>("N")
        .fallback_str("4")
        .display_fallback();

    let level = long("level")
        .help("Log level")
        .argument::<String>("LEVEL")
        .fallback_str("info")
        .debug_fallback();

    construct!(Options { jobs, level }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
