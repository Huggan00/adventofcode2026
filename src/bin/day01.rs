use std::io::{self, Read};
use std::collections::HashMap;


/// --- Day 1: Dusty Shed ---


fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Read the entire input from stdin into a string
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;

    // Parse the input into a vector of numbers
    let mut numbers: Vec<i64> = Vec::new();
    for line in input.lines() {
        let number: i64 = line.trim().parse()?;
        numbers.push(number);
    }
    let counts = counts_from_numbers(&numbers);

    let top_three = top_three_product(&counts);
    let bottom_three = bottom_three_product(&counts);

    println!("Product of top three numbers: {}", top_three);

    println!("Product of bottom three numbers: {}", bottom_three);

    Ok(())
}

fn counts_from_numbers(numbers: &[i64]) -> HashMap<i64, usize> {
    let mut counts: HashMap<i64, usize> = HashMap::new();
    for &number in numbers {
        *counts.entry(number).or_insert(0) += 1;
    }
    counts
}

fn top_three_product(counts: &HashMap<i64, usize>) -> i64 {
    // Sort the vector and take the top three elements by frequency
    let mut ranked: Vec<(&i64, &usize)> = counts.iter().collect();
    ranked.sort_unstable_by(|(value_a, count_a), (value_b, count_b)| {
        count_b.cmp(count_a).then_with(|| value_a.cmp(value_b))
    });

    ranked.iter().take(3).map(|&(&value, _)| value).product()
}

fn bottom_three_product(counts: &HashMap<i64, usize>) -> i64 {
    let mut ranked: Vec<(&i64, &usize)> = counts.iter().collect();
    ranked.sort_unstable_by(|(value_a, count_a), (value_b, count_b)| {
        count_b.cmp(count_a).then_with(|| value_a.cmp(value_b))
    });

    ranked.iter().rev().take(3).map(|&(&value, _)| value).product()
}