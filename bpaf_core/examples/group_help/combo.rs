use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Rectangle {
    width: u32,
    height: u32,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    argument: u32,
    rectangle: Rectangle,
}

fn options() -> OptionParser<Options> {
    let argument = long("argument")
        .help("Argument to process")
        .argument::<u32>("ARG")
        .fallback(30);

    let width = long("width")
        .help("Width of the rectangle")
        .argument::<u32>("W")
        .fallback(10);
    let height = long("height")
        .help("Height of the rectangle")
        .argument::<u32>("H")
        .fallback(10);
    let rectangle = construct!(Rectangle { width, height }).group_help("Takes a rectangle");

    construct!(Options {
        argument,
        rectangle
    })
    .to_options()
}

fn main() {
    println!("{:?}", options().run());
}
