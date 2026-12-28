use std::cmp::Reverse;
use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let input_file = &args[1];

    let content = fs::read_to_string(input_file).expect("Failed to load input file.");

    let mut records: HashMap<&str, u32> = HashMap::new();

    for line in content.lines() {
        let count = records.entry(line).or_insert(0);
        *count += 1;
    }

    let mut vec: Vec<_> = records.iter().collect();
    vec.sort_by_key(|r| Reverse(r.1));

    let result_most_often: u64 = vec
        .iter()
        .take(3)
        .map(|r| r.0.parse::<u64>().unwrap())
        .product();

    dbg!(result_most_often);

    let result_least_often: u64 = vec
        .iter()
        .rev()
        .take(3)
        .map(|r| r.0.parse::<u64>().unwrap())
        .product();

    dbg!(result_least_often);
}
