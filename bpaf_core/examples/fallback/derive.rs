use bpaf::*;

fn format_jobs(jobs: &usize) -> String {
    format!("\t[{jobs} jobs]")
}

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Name to greet
    #[bpaf(argument("NAME"), fallback(String::from("World")), display_fallback)]
    name: String,

    /// Number of parallel jobs
    #[bpaf(argument("N"), fallback(4), format_fallback(format_jobs))]
    jobs: usize,

    /// Verbosity level
    #[bpaf(argument("V"), fallback(String::from("info")), debug_fallback)]
    verbosity: String,
}

fn main() {
    println!("{:?}", options().run());
}
