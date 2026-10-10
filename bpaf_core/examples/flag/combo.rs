use bpaf::*;

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Options {
    decision: Decision,
    mode: Mode,
}

#[derive(Debug, Clone)]
enum Decision {
    Yes,
    No,
}

#[derive(Debug, Clone)]
enum Mode {
    Release,
    Debug,
}

fn options() -> OptionParser<Options> {
    let decision = long("decision")
        .help("Positive decision")
        .flag(Decision::Yes, Decision::No);

    // Unit variants combined into a sum, `debug` becomes the default
    // when neither flag is present
    let release = long("release")
        .help("Build in release mode")
        .req_flag(Mode::Release);
    let debug = long("debug")
        .help("Build in debug mode")
        .req_flag(Mode::Debug)
        .default();
    let mode = construct!([release, debug]);

    construct!(Options { decision, mode }).to_options()
}

fn main() {
    println!("{:?}", options().run());
}
