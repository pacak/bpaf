use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    distance: Distance,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
enum Distance {
    Km(f64),
    Miles(f64),
}

fn options() -> OptionParser<Options> {
    let km = long("distance")
        .help("Distance in km")
        .argument::<f64>("KM")
        .map(Distance::Km);

    let miles = long("distance")
        .help("Distance in miles")
        .argument::<f64>("MILES")
        .map(|d| Distance::Miles(d * 1.609344));

    // In a real application this decision comes from a config or environment
    let use_metric = true;

    // Without `into_box` the branches have different types and won't typecheck
    let distance = if use_metric {
        km.into_box()
    } else {
        miles.into_box()
    };

    construct!(Options { distance }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
