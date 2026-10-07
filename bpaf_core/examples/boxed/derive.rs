use bpaf::*;

fn miles_to_km(distance: f64) -> f64 {
    distance * 1.609344
}

fn distance() -> impl Parser<Output = f64> {
    let km = long("distance")
        .help("Distance in km")
        .argument::<f64>("KM");

    let miles = long("distance")
        .help("Distance in miles")
        .argument::<f64>("MILES")
        .map(miles_to_km);

    // In a real application this decision comes from a config or environment
    let use_metric = true;

    // Without `into_box` the branches have different types and won't typecheck
    if use_metric {
        km.into_box()
    } else {
        miles.into_box()
    }
}

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    // `boxed` applies `into_box` to the parser for this field
    #[bpaf(external(distance), boxed)]
    distance: f64,
}

fn main() {
    println!("{:?}", options().run());
}
