use std::collections::HashMap;
use advent_of_code_2026::input;


/// --- Day 1: Dusty Shed ---


fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Parse the input into a vector of numbers
    let numbers = input::read_multi_line_sequence_numbers(std::io::stdin().lock())?;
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