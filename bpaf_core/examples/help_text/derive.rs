use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(
    options,
    descr("Short description of the program"),
    header("This text goes before the options list.\n\nIt can contain multiple blocks."),
    footer("This text goes after the options list")
)]
struct Options {
    /// Argument to process
    #[bpaf(short('i'), argument("ARG"))]
    argument: u32,
}

fn main() {
    println!("{:?}", options().run());
}
