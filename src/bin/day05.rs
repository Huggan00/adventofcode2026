use std::collections::HashSet;
use std::io;
use std::io::BufRead;
use regex::Regex;
use itertools::iproduct;
use advent_of_code_2026::graphs::breadth_first;


// --- Day 5: Rhythmic Factory ---

#[derive(Debug, PartialEq, Eq)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace { from: u8, to: u8 },
    Octal,
    Backspace,
}

fn main() {
    let buttons: Vec<Button> = parse_buttons(io::stdin().lock()).expect("failed to parse buttons");

    println!("Part one: {}", part_one(&buttons));
    println!("Part two: {}", part_two(&buttons));
}

fn part_one(buttons: &Vec<Button>) -> u32 {
    let mut seen_results = HashSet::new();

    for (first, second, third) in iproduct!(buttons, buttons, buttons) {
        let mut displayed_value = 0;
        for button in [first, second, third] {
            displayed_value = apply_button(displayed_value, button);
        }
        seen_results.insert(displayed_value);
    }

    // return sum of all unique results
    seen_results.iter().sum()
}

fn part_two(buttons: &Vec<Button>) -> u32 {
    let mut seen_results = HashSet::new();

    let reachable: Vec<_> = breadth_first(0, |&displayed_value| {
        buttons.iter().map(move |button| apply_button(displayed_value, button))
    })
    .collect();

    for value in reachable {
        seen_results.insert(value);
    }

    // return sum of all unique results
    seen_results.iter().sum()
}

fn parse_buttons(mut reader: impl BufRead) -> io::Result<Vec<Button>> {
    let pattern = Regex::new(
        r"(?x)
        ^\[
            (?:
                (?<append>[0-9])
            | \*(?<multiply>[0-9])
            | /(?<divide>[0-9])
            | (?<from>[0-9])->(?<to>[0-9])
            | (?<oct>oct)
            | (?<bksp>bksp)
            )
        \]$
        ",
    )
    .expect("button regex is valid");

    let mut line = String::new();
    reader.read_line(&mut line)?;

    let invalid = |message: String| io::Error::new(io::ErrorKind::InvalidData, message);
    let mut buttons = Vec::new();

    for token in line.split_whitespace() {
        let captures = pattern
            .captures(token)
            .ok_or_else(|| invalid(format!("invalid button: {token}")))?;

        let button = if let Some(value) = captures.name("append") {
            let number = value.as_str().parse::<u8>()
                .map_err(|e| invalid(format!("invalid append value in {token}: {e}")))?;
            Button::Append(number)
        } else if let Some(value) = captures.name("multiply") {
            let number = value.as_str().parse::<u8>()
                .map_err(|e| invalid(format!("invalid multiplier in {token}: {e}")))?;
            Button::Multiply(number)
        } else if let Some(value) = captures.name("divide") {
            let number = value.as_str().parse::<u8>()
                .map_err(|e| invalid(format!("invalid divide value in {token}: {e}")))?;
            if number == 0 {
                return Err(invalid(format!("divide by zero in {token}")));
            }
            Button::Divide(number)
        } else if let Some(from) = captures.name("from") {
            Button::Replace {
                from: from.as_str().parse::<u8>()
                    .map_err(|e| invalid(format!("invalid replacement source in {token}: {e}")))?,
                to: captures["to"].parse::<u8>()
                    .map_err(|e| invalid(format!("invalid replacement target in {token}: {e}")))?,
            }
        } else if captures.name("oct").is_some() {
            Button::Octal
        } else if captures.name("bksp").is_some() {
            Button::Backspace
        } else {
            return Err(invalid(format!("unrecognized button: {token}")));
        };

        buttons.push(button);
    }

    Ok(buttons)
}

fn apply_button(displayed_value: u32, button: &Button) -> u32 {
    let result = match button {
        Button::Append(n) => displayed_value * 10 + *n as u32,
        Button::Multiply(n) => displayed_value * *n as u32,
        Button::Divide(n) => displayed_value / *n as u32,
        Button::Replace { from, to } => {
            let from = from.to_string();
            let to = to.to_string();

            displayed_value
                .to_string()
                .replace(from.as_str(), &to)
                .parse::<u32>()
                .expect("replacement result exceeds u32")
        }
        Button::Octal => format!("{displayed_value:o}")
            .parse::<u32>()
            .expect("octal result exceeds u32"),
        Button::Backspace => displayed_value / 10,
    };

    if result > 9999 {
        displayed_value
    } else {
        result
    }
}

// [9] [*9] [/2] [1->9] [oct] [bksp]

#[cfg(test)]
mod tests {
    use super::{part_one, part_two, parse_buttons};

    #[test]
    fn part_one_matches_example_sequences() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]".as_bytes();
        let buttons = parse_buttons(input).unwrap();

        assert_eq!(part_one(&buttons), 4268);
    }

    #[test]
    fn part_two_matches_example_sequences() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]".as_bytes();
        let buttons = parse_buttons(input).unwrap();

        assert_eq!(part_two(&buttons), 35332647);
    }
}
