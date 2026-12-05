use std::collections::HashSet;
use std::time::Instant;
use itertools::Itertools;
use crate::helper;

#[derive(Debug, PartialEq)]
enum Button {
    Append(u32),
    Mult(u32),
    Div(u32),
    Replace(String, String),
    Oct(),
    Bksp(),
}

impl TryFrom<&str> for Button {
    type Error = ();

    fn try_from(in_str: &str) -> Result<Self, Self::Error> {
        // relies on a very strict format with single-digit numbers
        let bytes = in_str.chars().collect_vec();
        if bytes[0] != '[' || bytes[bytes.len()-1] != ']' {
            return Err(())
        }
        match bytes[1] {
            'o' => return Ok(Button::Oct()),
            'b' => return Ok(Button::Bksp()),
            '*' => return Ok(Self::Mult(bytes[2].to_digit(10).unwrap())),
            '/' => return Ok(Self::Div(bytes[2].to_digit(10).unwrap())),
            _ => {},
        }
        if bytes.len() == 3 {
            return Ok(Button::Append(bytes[1].to_digit(10).unwrap()));
        } else if bytes.len() == 6 && bytes[2] == '-' && bytes[3] == '>' {
            let a = in_str.get(1..2).unwrap().to_string();
            let b = in_str.get(4..5).unwrap().to_string();
            return Ok(Button::Replace(a, b));
        }
        Err(())
    }
}

impl Button {
    // press a button for a given display value
    fn apply(&self, value: u32) -> u32 {
        match self {
            Button::Append(x) => if value == 0 { *x } else { 10 * value + *x },
            Button::Mult(x) => { value * *x },
            Button::Div(x) => { value / *x },
            Button::Replace(x, y) => {
                value.to_string()
                    .replace(x, y)
                    .parse::<u32>().unwrap()
            },
            Button::Oct() => {
                format!("{:o}", value)
                    .parse::<u32>().unwrap()
            }
            Button::Bksp() => { value / 10 }
        }
    }
    // get all values, reachable with one button press
    fn all_step_values(value: u32, buttons: &Vec<Button>) -> Vec<u32> {
        buttons.iter()
            .map(|b| b.apply(value))
            .dedup()
            .collect_vec()
    }
}

fn solve_part1(input_text: String) -> String {
    let buttons: Vec<Button> = input_text.trim().split_whitespace().map(|chunk| {
        Button::try_from(chunk).unwrap()
    }).collect();
    // println!("{:?}", buttons);

    let mut reachable: HashSet<u32> = HashSet::new();
    reachable.insert(0);
    for _round in 0..3 {
        let new_values: Vec<u32> = reachable.iter()
            .map(|val| Button::all_step_values(*val, &buttons))
            .flatten().collect();
        for v in new_values {
            reachable.insert(v);
        }
    }
    let result: u32 = reachable.iter().sum();
    result.to_string()
}

fn solve_part2(input_text: String) -> String {
    let buttons: Vec<Button> = input_text.trim().split_whitespace().map(|chunk| {
        Button::try_from(chunk).unwrap()
    }).collect();

    // we do not want to check the same values over and over
    // so every round gets its own set of 'new_reached' values
    // and we only check those in the next round
    let mut reachable: HashSet<u32> = HashSet::new();
    let mut last_reached: HashSet<u32> = HashSet::new();
    last_reached.insert(0);
    loop {
        let new_values: Vec<u32> = last_reached.iter()
            .map(|val| Button::all_step_values(*val, &buttons))
            .flatten()
            .filter(|&x| x < 10000 && !reachable.contains(&x))
            .collect();
        for x in last_reached {
            reachable.insert(x);
        }
        last_reached = HashSet::from_iter(new_values);
        // no new values?
        if last_reached.is_empty() { break; }
    }
    let result: u32 = reachable.iter().sum();
    result.to_string()
}


pub fn solve() {
    let input_text = helper::fetch_cache_input_text(2026, 5).expect("Could not fetch input");
    let _ = example_text();

    let start = Instant::now();
    let solution1 = solve_part1(input_text.clone());
    let end1 = Instant::now();
    let solution2 = solve_part2(input_text);
    let end2 = Instant::now();

    print!(
        "Part 1: {}\t({:?})\nPart 2: {}\t({:?})\n",
        solution1, end1 - start,
        solution2, end2 - end1,
    );
}

fn example_text() -> String {
    String::from(
        "[9] [*9] [/2] [1->9] [oct] [bksp]",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_button_ops() {
        assert_eq!(Button::Append(3).apply(0), 3);
        assert_eq!(Button::Append(3).apply(3), 33);
        assert_eq!(Button::Mult(11).apply(0), 0);
        assert_eq!(Button::Mult(11).apply(123), 1353);
        assert_eq!(Button::Div(7).apply(118), 16);
        assert_eq!(Button::Div(7).apply(16), 2);
        assert_eq!(Button::Replace("1".to_string(), "8".to_string()).apply(101), 808);
        assert_eq!(Button::Oct().apply(123), 173);
        assert_eq!(Button::Oct().apply(173), 255);
        assert_eq!(Button::Bksp().apply(26), 2);
        assert_eq!(Button::Bksp().apply(2), 0);
    }

    #[test]
    fn test_part1() {
        assert_eq!(solve_part1(example_text()), "4268");
    }
    #[test]
    fn test_part2() {
        assert_eq!(solve_part2(example_text()), "35332647");
    }
}
