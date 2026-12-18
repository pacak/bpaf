use bpaf::*;

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
#[bpaf(options)]
struct Options {
    /// Opt in for premium services
    #[bpaf(short, long)]
    premium: bool,

    #[bpaf(external(cmd), many)]
    commands: Vec<Cmd>,
}

#[derive(Debug, Clone, Bpaf)]
#[allow(dead_code)]
enum Cmd {
    /// Performs eating action
    #[bpaf(command, lazy)]
    Eat(#[bpaf(positional("FOOD"))] String),

    /// Performs drinking action
    #[bpaf(command, lazy)]
    Drink {
        /// Are you going to drink coffee?
        coffee: bool,
    },

    /// Performs taking a nap action
    #[bpaf(command, lazy)]
    Sleep {
        #[bpaf(argument("HOURS"))]
        time: usize,
    },
}

fn main() {
    println!("{:?}", options().run());
}
