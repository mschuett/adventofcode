use std::time::Instant;
use itertools::Itertools;
use crate::helper;

fn read_params(input: &str) -> (&str, usize, usize) {
    let lines = input.trim().lines()
        .map(|line| line.trim().split_whitespace().collect_vec())
        .collect_vec();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[1].len(), 3);
    assert_eq!(lines[0][0], "Seed:");
    assert_eq!(lines[1][0], "Password");
    assert_eq!(lines[1][1], "start:");
    assert_eq!(lines[2][1], "length:");
    let seed: &str = &lines[0][1];
    let pw_start: usize = lines[1][2].parse::<usize>().unwrap() - 1;  // for 0-based indices
    let pw_len: usize = lines[2][2].parse::<usize>().unwrap();
    (seed, pw_start, pw_len)
}

// the simple approach for part 1
fn generate_pw_sequence(required_len: usize, seed: &str) -> Vec<char> {
    let mut chars = seed.chars().collect_vec();
    let mut step: usize = 1;
    while chars.len() < required_len {
        let mut chunk = chars[step-1..2*step-1].to_vec();
        chunk.reverse();
        // println!("step {}, len {}/{}, chars {} + {}",
        //          step, chars.len(), required_len,
        //          chars.iter().collect::<String>(), chunk.iter().collect::<String>());
        chars.append(&mut chunk);
        step += 1;
    }
    chars
}

fn solve_part1(input_text: String) -> String {
    let (seed, pw_start, pw_len) = read_params(&input_text);
    let chars = generate_pw_sequence(pw_start + pw_len, &seed);
    chars[pw_start..pw_start+pw_len].iter().collect::<String>()
}

// Part 2
/* idea here: the string grows by ternary numbers T(n)=1,3,6,10,...
 * each of these numbers is a folding or mirror point.
 * the range of n chars before T(n) was copied from index n.
 * simplified: for a char[x] with x = T(n)-m, the char is generated from x1 = n+m
 *
 * to implement:
 * a) the string length is not T(n), but T(n)+seed.len()
 * b) recursion to follow these foldings back to the seed
 */
fn get_char_at(index: usize, seed: &Vec<char>, folding_points: &Vec<usize>) -> char {
    let mut i = index;
    while i >= seed.len() {
        let (n, fold) = folding_points.iter().enumerate().find(|(_, x)| **x >= i).expect("no fold");
        let diff = fold - i;
        i = n + diff;
    }
    seed[i]
}

// note: I tried an Iterator, but that becomes slower
fn folding_points_up_to(limit: usize, seed_len: usize) -> Vec<usize> {
    let mut n = 1;
    let mut result = Vec::new();
    loop {
        let ternary = n * (n+1) / 2;
        let point = ternary + seed_len - 1;
        result.push(point);
        if point >= limit {
            return result
        }
        n += 1;
    }
}

fn get_password_folding(seed: &str, pw_start: usize, pw_len: usize) -> String {
    let folding_points = folding_points_up_to(pw_start + pw_len, seed.len());
    println!("{} folding points: {:?}...", folding_points.len(), &folding_points[0..10]);
    let mut chars: Vec<char> = Vec::new();
    for i in pw_start..pw_start+pw_len {
        chars.push(get_char_at(i, &seed.chars().collect_vec(), &folding_points))
    }
    chars.iter().collect::<String>()
}

// test part 2 approach on part 1 input first
fn solve_part1_folding(input_text: String) -> String {
    let (seed, pw_start, pw_len) = read_params(&input_text);
    get_password_folding(&seed, pw_start, pw_len)
}

fn solve_part2(input_text: String) -> String {
    const PART2_OFFSET: usize = 100000000000000;
    let (seed, pw_start, pw_len) = read_params(&input_text);
    get_password_folding(&seed, pw_start+PART2_OFFSET, pw_len)
}

pub fn solve() {
    let input_text = helper::fetch_cache_input_text(2026, 8).expect("Could not fetch input");
    let _ = example_text();

    let start = Instant::now();
    let solution1 = solve_part1_folding(input_text.clone());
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
        "\
Seed: abcde
Password start: 60
Password length: 8
",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(solve_part1(example_text()), "dceacbed");
    }
    #[test]
    fn test_part1_folding_partial() {
        // compare folding approach with simple generation
        let len = 1000;
        let seed = "abcde";
        let expected = generate_pw_sequence(len, seed);
        let folding_points = folding_points_up_to(len, seed.len());

        for i in 0..expected.len() {
            assert_eq!((i,expected[i]), (i,get_char_at(i, &seed.chars().collect_vec(), &folding_points)));
        }
    }

    #[test]
    fn test_part1_folding() {
        assert_eq!(solve_part1_folding(example_text()), "dceacbed");
    }

    #[test]
    fn test_part2() {
        assert_eq!(solve_part2(example_text()), "edebcaac");
    }
}
