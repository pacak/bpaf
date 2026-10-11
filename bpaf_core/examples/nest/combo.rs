use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    point: Point,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Point {
    x: i32,
    y: i32,
}

fn options() -> OptionParser<Options> {
    let x = positional("X").help("X coordinate");
    let y = positional("Y").help("Y coordinate");

    // `--point` acts as a trigger for the nested parser
    let point = long("point")
        .help("Coordinates of a point")
        .nest(construct!(Point { x, y }));

    construct!(Options { point }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
