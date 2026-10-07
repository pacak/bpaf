use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Number of parallel jobs
    #[bpaf(argument("N"), fallback_str("4"), display_fallback)]
    jobs: usize,

    /// Log level
    #[bpaf(argument("LEVEL"), fallback_str("info"), debug_fallback)]
    level: String,
}

fn main() {
    println!("{:?}", options().run());
}
