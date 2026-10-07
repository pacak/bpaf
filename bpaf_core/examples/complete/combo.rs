use bpaf::complete::Fs;
use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    name: String,
    file: String,
    color: String,
    count: u32,
}

fn complete_name(input: &str) -> Vec<(String, Option<String>)> {
    let names = ["Yuri", "Lupusregina", "Solution", "Shizu", "Entoma"];
    names
        .iter()
        .filter(|name| name.starts_with(input))
        .map(|name| (name.to_string(), None))
        .collect()
}

fn options() -> OptionParser<Options> {
    let name = short('n')
        .long("name")
        .help("Specify character's name")
        .argument::<String>("NAME")
        .complete(complete_name);

    let file = short('f')
        .long("file")
        .help("File to process")
        .argument::<String>("FILE")
        .complete(Fs::default().suffix(".txt"));

    let color = positional::<String>("COLOR")
        .help("Pick a color")
        .complete(&["red", "green", "blue"][..]);

    let count = any("COUNT", |s: &str| s.parse::<u32>().ok())
        .help("Pick a count")
        .complete(|input: &str| {
            ["0", "10", "100"]
                .iter()
                .filter(|count| count.starts_with(input))
                .map(|count| (count.to_string(), None))
                .collect()
        });

    construct!(Options {
        name,
        file,
        color,
        count
    })
    .to_options()
}

fn main() {
    println!("{:?}", options().run());
}
