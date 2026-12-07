use advent_of_code_2026::input;

// --- Day 4: Perilous Pier ---

fn main() {

    let input = input::read_multi_line_sequence(std::io::stdin().lock()).unwrap();

    println!("Total cost: {}", part_one(&input));

    println!("Total cost (part two): {}", part_two(&input));
}

fn part_one(input: &Vec<String>) -> i64 {
    let mut total_cost = 0;

    for barcode in input.iter() {
        total_cost += process_barcode(&barcode);
    }
    total_cost as i64
}

fn part_two(input: &Vec<String>) -> i64 {
    let barcode = input.join("");
    process_barcode(&barcode) as i64
}

fn process_barcode(barcode: &String) -> usize {
    let mut pattern_length = 1;

    'outer: loop {
        let mut pattern = vec!['?'; pattern_length];
        let mut pattern_position = 0;
        for char in barcode.chars() {
            if char != '?' {
                if pattern[pattern_position] == '?' {
                    pattern[pattern_position] = char;
                } else if pattern[pattern_position] != char {
                    pattern_length += 1;
                    continue 'outer;
                }
            }
            pattern_position += 1;
            pattern_position %= pattern_length;
        }
        break 'outer;
    }
    pattern_length
}

#[cfg(test)]
mod tests {
    use super::{part_one};

    #[test]
    fn test_part_one() {
        let input = vec![
            "rgbrgbrgbr".to_string(),
            "?rv".to_string(),
            "o??v???y".to_string(),
            "??bg?v??".to_string(),
            "??b?????".to_string(),
            "???".to_string(),
        ];
        assert_eq!(part_one(&input), 16);
    }
}