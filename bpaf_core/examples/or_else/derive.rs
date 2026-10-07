use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    #[bpaf(external)]
    desert: Desert,
}

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
enum Desert {
    /// Pick an apple
    Apple,
    /// Pick a banana
    Banana,
    /// Pick an orange
    Orange,
}

fn main() {
    println!("{:?}", options().run());
}
