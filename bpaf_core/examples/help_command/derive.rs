use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Produce verbose output
    #[bpaf(short, long)]
    verbose: bool,

    #[bpaf(external)]
    action: Action,
}

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(or_else(help::command))]
enum Action {
    /// Add files to the index
    #[bpaf(command, short('a'), help("Add files"))]
    Add {
        /// File to process
        #[bpaf(positional("FILE"), some("Need at least one file"))]
        files: Vec<String>,
    },

    /// Remove files from the index
    #[bpaf(command, long("rm"), help("Remove files"))]
    Remove {
        /// File to process
        #[bpaf(positional("FILE"), some("Need at least one file"))]
        files: Vec<String>,
    },
}

fn main() {
    println!("{:?}", options().run());
}
