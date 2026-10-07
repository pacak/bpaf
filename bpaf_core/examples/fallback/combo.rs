use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    name: String,
    jobs: usize,
    verbosity: String,
}

fn format_jobs(jobs: &usize) -> String {
    format!("\t[{jobs} jobs]")
}

fn options() -> OptionParser<Options> {
    let name = long("name")
        .help("Name to greet")
        .argument::<String>("NAME")
        .fallback(String::from("World"))
        .display_fallback();

    let jobs = long("jobs")
        .help("Number of parallel jobs")
        .argument::<usize>("N")
        .fallback(4)
        .format_fallback(format_jobs);

    let verbosity = long("verbosity")
        .help("Verbosity level")
        .argument::<String>("V")
        .fallback(String::from("info"))
        .debug_fallback();

    construct!(Options {
        name,
        jobs,
        verbosity
    })
    .to_options()
}

fn main() {
    println!("{:?}", options().run());
}
