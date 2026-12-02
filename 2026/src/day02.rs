use crate::helper;
use std::collections::VecDeque;

#[derive(Debug)]
struct Robot {
    waypoints: Vec<char>,
    program: VecDeque<char>,
    pos: usize,
    distance: usize,
}
impl Robot {
    fn new(program: &str) -> Robot {
        Robot {
            waypoints: "roygbv".chars().collect(),
            program: program.trim().chars().collect(),
            pos: 0,
            distance: 0,
        }
    }
    fn step(&mut self) -> Result<(), &'static str> {
        let dst = match self.program.pop_front() {
            Some(c) => c,
            None => return Err("End of program"),
        };
        let i = self.waypoints.iter().position(|&x| x == dst).unwrap();
        let way = if i > self.pos {
            i - self.pos
        } else {
            self.waypoints.len() + i - self.pos
        };
        self.distance += way;
        self.pos = i;
        Ok({})
    }
    fn rewrite_program(&mut self) {
        let mut new_program: VecDeque<char> = VecDeque::with_capacity(self.program.len());
        // with static waypoints, the optimal order is also static.
        // we only have to count occurrences to generate a new program.
        for best_wp in "oygbvr".chars().rev() {
            let count = self.program.iter().filter(|&c| *c == best_wp).count();
            for _ in 0..count {
                new_program.push_back(best_wp);
            }
        }
        self.program = new_program;
    }
}

fn solve_part1(input_text: String) -> String {
    let mut bot = Robot::new(&*input_text);
    while bot.step().is_ok() {
        // println!("{:?}", bot);
    }
    bot.distance.to_string()
}

fn solve_part2(input_text: String) -> String {
    let mut bot = Robot::new(&*input_text);
    bot.rewrite_program();
    // println!("part 2, rewritten program: {}", bot.program.iter().collect::<String>());

    while bot.step().is_ok() {
        // println!("{:?}", bot);
    }
    bot.distance.to_string()
}


pub fn solve() {
    let input_text = helper::fetch_cache_input_text(2026, 2).expect("Could not fetch input");
    let _ = example_text();

    print!(
        "Part 1: {}\nPart 2: {}\n",
        solve_part1(input_text.clone()),
        solve_part2(input_text)
    );
}

fn example_text() -> String {
    String::from(
        "obbvb",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let result = solve_part1(example_text());
        assert_eq!(result, "16");
    }

    #[test]
    fn test_part1a() {
        let result = solve_part1("roygbv".to_string());
        assert_eq!(result, "11");
    }
    #[test]
    fn test_part1b() {
        let result = solve_part1("vbgyor".to_string());
        assert_eq!(result, "30");
    }
    #[test]
    fn test_part1c() {
        let result = solve_part1("vvvvvv".to_string());
        assert_eq!(result, "35");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2("rybryb".to_string());
        assert_eq!(result, "32");
    }
    #[test]
    fn test_part2a() {
        let result = solve_part2("vrvbvg".to_string());
        assert_eq!(result, "33");
    }
    #[test]
    fn test_part2b() {
        let result = solve_part2("groovyyoyo".to_string());
        assert_eq!(result, "55");
    }
    #[test]
    fn test_part2c() {
        let result = solve_part2("roygbvroygbvroygbv".to_string());
        assert_eq!(result, "103");
    }
}

