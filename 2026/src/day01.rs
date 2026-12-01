use std::collections::HashMap;
use crate::helper;

fn input_to_numbers(input_text: String) -> Vec<i16> {
    let lines = input_text.trim().split("\n").collect::<Vec<&str>>();
    let words = lines
        .iter()
        .map(|x| x.trim())
        .collect::<Vec<&str>>();
    words
        .iter()
        .map(|x| x.parse::<i16>().unwrap())
        .collect::<Vec<i16>>()
}

fn top3_ids(numbers: &Vec<i16>) -> (Vec<u32>, Vec<u32>) {
    let mut map: HashMap<i16, u16> = HashMap::with_capacity(numbers.len());
    numbers.iter().for_each(|id| {
        map.entry(*id).and_modify(|v| *v += 1).or_insert(1);
    });
    let mut toplist: Vec<(&i16, &u16)> = map.iter().collect();
    toplist.sort_by_key(|x| x.1);
    let lowest = toplist.iter().take(3).map(|x| x.0.clone() as u32).collect();
    let highest = toplist.iter().rev().take(3).map(|x| x.0.clone() as u32).collect();
    (lowest, highest)
}

fn solve_part1(input_text: String) -> String {
    let numbers = input_to_numbers(input_text);
    let (_, highest) = top3_ids(&numbers);
    let product: u32 = highest.iter().product();
    product.to_string()
}

fn solve_part2(input_text: String) -> String {
    let numbers = input_to_numbers(input_text);
    let (lowest, _) = top3_ids(&numbers);
    let product: u32 = lowest.iter().product();
    product.to_string()

}

pub fn solve() {
    let input_text = helper::fetch_cache_input_text(2026, 1).expect("Could not fetch input");
    let _ = example_text();

    print!(
        "Part 1: {}\nPart 2: {}\n",
        solve_part1(input_text.clone()),
        solve_part2(input_text)
    );
}

fn example_text() -> String {
    String::from(
        "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let result = solve_part1(example_text());
        assert_eq!(result, "186276");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(example_text());
        assert_eq!(result, "193050");
    }
}
