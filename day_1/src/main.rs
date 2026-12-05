use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let input_file = &args[1];
    println!("{input_file}");

    println!("Reading file input");
    let content = fs::read_to_string(input_file).expect("Failed to load input file.");

    let lines: Vec<&str> = content.lines().collect();

    for line in &lines {
        println!("{line}");
    }
}
