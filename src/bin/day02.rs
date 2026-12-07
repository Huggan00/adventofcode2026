use advent_of_code_2026::input::read_single_line_sequence;
use std::{collections::HashMap};

/*
--- Day 2: Fulminating Farmland ---

roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv

obbvb

rybryb -> rrbbyy

*/

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let benchmark = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [arg] if arg == "--bench" => true,
        _ => return Err("Usage: day02 [--bench]".into()),
    };

    let sequence = read_single_line_sequence(std::io::stdin().lock())?;

    println!("Part 1 (naive): {}", part_one_traversal(&sequence));
    println!("Part 1 (hashmap): {}", part_one_hash(&sequence));
    println!("Part 1 (calculation): {}", part_one_step_calc(&sequence));

    println!("Part 2 (sorted): {}", part_two_sort(&sequence));
    println!("Part 2 (count): {}", part_two_sum(&sequence));

    if benchmark {
        println!("\nAverage time per run (10,000 runs):");
        benchmark_solution("Part 1 traversal", part_one_traversal, &sequence);
        benchmark_solution("Part 1 lookup", part_one_hash, &sequence);
        benchmark_solution("Part 1 calculation", part_one_step_calc, &sequence);
        benchmark_solution("Part 2 sort", part_two_sort, &sequence);
        benchmark_solution("Part 2 count", part_two_sum, &sequence);
    }

    Ok(())
}

fn part_one_traversal(sequence: &str) -> usize {
    let pattern = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut position = 0;
    let mut total_steps = 0;

    for target in sequence.chars() {
        assert!(pattern.contains(&target), "invalid pattern character: {target}");

        loop {
            position = (position + 1) % pattern.len();
            total_steps += 1;
            if pattern[position] == target {
                break;
            }
        }
    }

    total_steps
}

fn part_one_hash(sequence: &str) -> usize {
    let step_lookup = calculate_step_lookup();

    let chars: Vec<_> = std::iter::once('r').chain(sequence.chars()).collect();

    let mut total_steps = 0;

    for window in chars.windows(2) { // windows
        let from = window[0];
        let to = window[1];
        total_steps += step_lookup[&(from, to)];
    }

    total_steps
}

fn part_one_step_calc(sequence: &str) -> usize {
    let mut previous = 0;
    let mut total_steps = 0;

    for character in sequence.chars() {
        let next = match character {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("invalid pattern character: {character}"),
        };
        total_steps += (next + 6 - previous - 1) % 6 + 1;
        previous = next;
    }

    total_steps
}

fn part_two_sort(sequence: &str) -> usize {
    let sorted_sequence = sort_sequence(&sequence);
    let step_lookup = calculate_step_lookup();

    let chars: Vec<_> = std::iter::once('r').chain(sorted_sequence.chars()).collect();

    let mut total_steps = 0;

    for window in chars.windows(2) {
        let from = window[0];
        let to = window[1];
        total_steps += step_lookup[&(from, to)];
    }

    total_steps
}

fn part_two_sum(sequence: &str) -> usize {
    let order = ['r', 'v', 'b', 'g', 'y', 'o'];
    let mut counts = [0; 6];

    for character in sequence.chars() {
        let index = order.iter().position(|&color| color == character)
            .expect("invalid pattern character");
        counts[index] += 1;
    }

    let mut previous = 0;
    let mut total_steps = 0;
    for (index, count) in counts.into_iter().enumerate() {
        if count == 0 {
            continue;
        }

        let distance = (previous + order.len() - index) % order.len();
        total_steps += if distance == 0 { order.len() } else { distance };
        total_steps += (count - 1) * order.len();
        previous = index;
    }

    total_steps
}

fn calculate_step_lookup() -> HashMap<(char, char), usize> {
    let pattern = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut table = HashMap::new();

    for (from_index, &from) in pattern.iter().enumerate() {
        for (to_index, &to) in pattern.iter().enumerate() {
            let distance = (to_index + pattern.len() - from_index) % pattern.len();
            let distance = if distance == 0 { pattern.len() } else { distance };

            table.insert((from, to), distance);
        }
    }

    table
}

fn sort_sequence(sequence: &str) -> String {
    let order = ['r', 'v', 'b', 'g', 'y', 'o'];

    let mut sorted_sequence = sequence.chars().collect::<Vec<_>>();
    sorted_sequence.sort_by_key(|c| order.iter().position(|&o| o == *c).unwrap());
    sorted_sequence.into_iter().collect()
}

fn benchmark_solution(name: &str, solution: fn(&str) -> usize, sequence: &str) {
    use std::{hint::black_box, time::Instant};

    const RUNS: u32 = 10_000;

    for _ in 0..100 {
        black_box(solution(black_box(sequence)));
    }

    let start = Instant::now();
    for _ in 0..RUNS {
        black_box(solution(black_box(sequence)));
    }
    let average = start.elapsed() / RUNS;
    println!("{name}: {average:?}");
}

#[cfg(test)]
mod tests {
    use super::{part_one_hash, part_one_step_calc, part_one_traversal, part_two_sort, part_two_sum};

    #[test]
    fn part_one_matches_example_sequences() {
        let cases = [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        for (sequence, expected) in cases {
            assert_eq!(part_one_traversal(sequence), expected, "traversal: {sequence}");
            assert_eq!(part_one_hash(sequence), expected, "lookup: {sequence}");
            assert_eq!(part_one_step_calc(sequence), expected, "calculation: {sequence}");
        }
    }

    #[test]
    fn part_two_matches_example_sequences() {
        let cases = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (sequence, expected) in cases {
            assert_eq!(part_two_sort(sequence), expected, "sort: {sequence}");
            assert_eq!(part_two_sum(sequence), expected, "count: {sequence}");
        }
    }
}
