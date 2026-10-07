use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Increase the verbosity level
    #[bpaf(short, long, req_flag(()), count)]
    verbosity: usize,
}

fn main() {
    println!("{:?}", options().run());
}
