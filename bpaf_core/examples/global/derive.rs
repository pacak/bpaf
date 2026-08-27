use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Produce verbose output
    #[bpaf(short, long, global)]
    verbose: bool,

    #[bpaf(external)]
    action: Action,
}

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
enum Action {
    /// Add a file
    #[bpaf(command)]
    Add {
        /// File to add
        #[bpaf(positional("FILE"))]
        file: String,
    },

    /// Remove a file
    #[bpaf(command)]
    Remove {
        /// File to remove
        #[bpaf(positional("FILE"))]
        file: String,
    },
}

fn main() {
    println!("{:?}", options().run());
}
