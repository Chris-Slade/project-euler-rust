extern crate clap;
use clap::{App, Arg};

mod problem_77;
mod problem_92;

fn main() {
    let matches = App::new("Project Euler")
        .version("0.1.0")
        .about("Solves several Project Euler problems")
        .arg(
            Arg::with_name("problem")
                .short("p")
                .long("problem")
                .value_name("PROBLEM")
                .help("The number of the problem to solve")
                .takes_value(true),
        )
        .get_matches();
    match matches.value_of("problem") {
        Some("77") => {
            let result = problem_77::solve();
            match result {
                Some((i, digits)) => println!(
                    "The first number that can be partitioned into >=5,000 prime \
                     parts is {} with {} parts",
                    i, digits
                ),
                None => println!("Result not found"),
            }
        }
        Some("92") => println!("{} numbers arrive at 89", problem_92::solve()),
        Some(problem) => println!("Solution not found for problem {}", problem),
        None => println!("No problem specified"),
    }
}
