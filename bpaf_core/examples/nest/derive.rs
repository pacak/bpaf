use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    #[bpaf(external)]
    point: Point,
}

/// Coordinates of a point
#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(nest, long("point"))]
struct Point {
    /// X coordinate
    #[bpaf(long, argument("X"))]
    x: i32,
    /// Y coordinate
    #[bpaf(long, argument("Y"))]
    y: i32,
}

fn main() {
    println!("{:?}", options().run());
}
