use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Number to process
    #[bpaf(
        argument::<u32>("N"),
        fallback(0),
        or_exit(|error| Exit::failure(format!("error: {}", error.to_string().trim_end())))
    )]
    number: u32,
}

fn main() {
    println!("{:?}", options().run());
}
