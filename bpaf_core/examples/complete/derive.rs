use bpaf::complete::Fs;
use bpaf::*;

fn complete_name(input: &str) -> Vec<(String, Option<String>)> {
    let names = ["Yuri", "Lupusregina", "Solution", "Shizu", "Entoma"];
    names
        .iter()
        .filter(|name| name.starts_with(input))
        .map(|name| (name.to_string(), None))
        .collect()
}

fn complete_count(input: &str) -> Vec<(String, Option<String>)> {
    ["0", "10", "100"]
        .iter()
        .filter(|count| count.starts_with(input))
        .map(|count| (count.to_string(), None))
        .collect()
}

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Specify character's name
    #[bpaf(short, long, argument("NAME"), complete(complete_name))]
    name: String,

    /// File to process
    #[bpaf(short, long, argument("FILE"), complete(Fs::default().suffix(".txt")))]
    file: String,

    /// Pick a color
    #[bpaf(positional("COLOR"), complete(&["red", "green", "blue"][..]))]
    color: String,

    /// Pick a count
    #[bpaf(any("COUNT", |s: &str| s.parse::<u32>().ok()), complete(complete_count))]
    count: u32,
}

fn main() {
    println!("{:?}", options().run());
}
