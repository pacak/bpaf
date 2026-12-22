use bpaf::*;
use std::path::PathBuf;

// at this point combinatoric approach is probably cleaner,
// at least for the group parser.

#[derive(Debug, Clone, Bpaf)]
#[bpaf(generate(group), nest,  long, map::<Vec<PathBuf>>(|g| g.0))]
#[allow(dead_code)]
/// Start a group of files
struct StartGroup(
    /// File in a group
    #[bpaf(positional("FILE"), many, and_also(end()))]
    Vec<PathBuf>,
);

#[derive(Debug, Clone, Bpaf)]
#[bpaf(generate(end), optional, map::<()>(|_| ()))]
#[allow(dead_code)]
enum EndGroup {
    #[bpaf(long, then_exit(Exit::current_parser))]
    /// End a group of files
    EndGroup,
}

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    #[bpaf(external(group), many)]
    groups: Vec<Vec<PathBuf>>,

    /// File outside a group
    #[bpaf(positional("FILE"), many)]
    files: Vec<PathBuf>,
}

fn main() {
    println!("{:?}", options().run());
}
