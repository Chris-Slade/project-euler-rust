mod problem_77;

fn main() {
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
