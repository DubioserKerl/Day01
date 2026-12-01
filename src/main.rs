use std::fs;  
use std::collections::HashMap;

const FILENAME:&str="input.txt";

fn parse_numbers(input: &str) -> Result<Vec<i32>, std::num::ParseIntError> {
    input.lines().map(str::parse).collect()
}


fn main() {
    let contents = fs::read_to_string(FILENAME)
        .expect("Should have been able to read the file");
    //println!("File contents:\n{}", contents);

    let numbers: Vec<i32> = parse_numbers(&contents).expect("Failed to parse numbers");
    
    let mut counts = HashMap::new();

    for number in numbers {
        *counts.entry(number).or_insert(0) += 1;
    }
    println!("Counts:\n{:?}", counts);

    let mut entries: Vec<_> = counts.iter().collect();
    entries.sort_by_key(|&(_, value)| std::cmp::Reverse(*value));

    let mut high_product = 1;
    for (key, value) in entries.clone().into_iter().take(3) {
        high_product *= key;
        println!("{key}: {value}");
    }
    entries.sort_by_key(|&(_, value)| *value);
    let mut low_product = 1;
    for (key, value) in entries.clone().into_iter().take(3) {
        low_product *= key;
        println!("{key}: {value}");
    }

    println!("Product of 3 highest numbers: {high_product}");
    println!("Product of 3 lowest numbers: {low_product}");
    

}
