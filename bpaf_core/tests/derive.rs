use bpaf::*;
//use bpaf_derive::Bpaf;

#[test]
fn help_with_default_parse() {
    #[derive(Debug, Clone, Bpaf)]
    #[allow(dead_code)]
    #[bpaf(options, fallback(Action::CheckConnection))]
    enum Action {
        /// Add a new TODO item
        #[bpaf(command)]
        Add(
            /// Item to track
            #[bpaf(positional("ITEM"))]
            String,
        ),

        /// Test connection to the server
        #[bpaf(command)]
        CheckConnection,
    }

    let parser = action();

    let help = parser.run_inner("add --help").unwrap_err().unwrap_stdout();

    let expected_help = "\
Add a new TODO item

Usage: app add ITEM

Available positional items:
    ITEM        Item to track

Available options:
    -h, --help  Prints help information
";
    assert_eq!(expected_help, help);

    let help = parser.run_inner("--help").unwrap_err().unwrap_stdout();

    let expected_help = "\
Usage: app [COMMAND ...]

Available options:
    -h, --help        Prints help information

Available commands:
    add               Add a new TODO item
    check-connection  Test connection to the server
";
    assert_eq!(expected_help, help);
}

#[test]
fn command_and_fallback() {
    #[derive(Debug, Clone, Bpaf)]
    #[allow(dead_code)]
    enum Action {
        /// Add a new TODO item
        #[bpaf(command)]
        Add(String),

        /// Does nothing
        /// in two lines
        #[bpaf(command)]
        NoAction,
    }

    use bpaf::Parser;
    let parser = action().fallback(Action::NoAction).to_options();

    let help = parser.run_inner("add --help").unwrap_err().unwrap_stdout();

    let expected_help = "\
Add a new TODO item

Usage: app add ARG

Available positional items:
    ARG

Available options:
    -h, --help  Prints help information
";
    assert_eq!(expected_help, help);

    let help = parser.run_inner("--help").unwrap_err().unwrap_stdout();

    let expected_help = "\
Usage: app [COMMAND ...]

Available options:
    -h, --help  Prints help information

Available commands:
    add         Add a new TODO item
    no-action   Does nothing in two lines
";
    assert_eq!(expected_help, help);
}

#[test]
fn single_unit_command() {
    #[derive(Bpaf, Debug, Clone, Eq, PartialEq)]
    #[bpaf(command)]
    struct One;

    let parser = one().to_options();
    let help = parser.run_inner("--help").unwrap_err().unwrap_stdout();
    let expected = "\
Usage: app COMMAND ...

Available options:
    -h, --help  Prints help information

Available commands:
    one
";
    assert_eq!(help, expected);

    let r = parser.run_inner("one").unwrap();
    assert_eq!(r, One);
}

#[test]
fn literal_unit_variant() {
    #[derive(Bpaf, Debug, Clone, Eq, PartialEq)]
    #[bpaf(options)]
    enum Opt {
        /// Show the status
        #[bpaf(literal("status"), short('s'))]
        Status,
        #[bpaf(literal("stop"))]
        Stop,
    }

    let parser = opt();
    assert_eq!(parser.run_inner("status").unwrap(), Opt::Status);
    assert_eq!(parser.run_inner("s").unwrap(), Opt::Status);
    assert_eq!(parser.run_inner("stop").unwrap(), Opt::Stop);
}

#[test]
fn pure_optional() {
    #[derive(Bpaf, Debug, Clone)]
    #[bpaf(options)]
    struct Opts {
        #[bpaf(pure(Default::default()))]
        foo: Option<Vec<u32>>,
    }

    assert_eq!(opts().run_inner("").unwrap().foo, None);
}

#[test]
fn fallback_to_str_works() {
    #[derive(Debug, Clone, Bpaf)]
    #[bpaf(options)]
    struct Opts {
        #[bpaf(argument, fallback_str("42"))]
        num: u32,
    }

    let r = opts().run_inner("").unwrap();
    assert_eq!(r.num, 42);
}

#[test]
fn untyped_consumers_with_postprocessing() {
    fn double(x: u32) -> u32 {
        x * 2
    }
    fn parse_num(s: String) -> Result<u32, std::num::ParseIntError> {
        s.parse()
    }
    fn to_string(x: u32) -> String {
        x.to_string()
    }

    #[derive(Debug, Clone, Bpaf)]
    #[bpaf(options)]
    struct Opts {
        #[bpaf(map(double))]
        doubled: u32,
        #[bpaf(parse(parse_num))]
        parsed: u32,
        #[bpaf(map::<String>(to_string))]
        stringified: String,
    }

    let r = opts()
        .run_inner("--doubled=3 --parsed 4 --stringified 5")
        .unwrap();
    assert_eq!(r.doubled, 6);
    assert_eq!(r.parsed, 4);
    assert_eq!(r.stringified, "5");
}
