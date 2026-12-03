use crate::helper;

const DIM: usize = 150;
type BitForest = [[bool; DIM]; DIM];

fn read_input(input_text: String) -> BitForest {
    // not sure if bool is easier to compare than chars, but I want an array
    let mut bf: BitForest = [[false; DIM]; DIM];
    for (y, line) in input_text.trim().lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                bf[y][x] = true;
            }
        }
    }
    bf
}

// part 1, only straight edges
fn count_all_squares1(bf: &BitForest) -> u32 {
    let mut count: u32 = 0;
    for y in 0..DIM {
        for x in 0..DIM {
            if !bf[y][x] { continue; }
            count += count_squares_from1(bf, (x, y));
        }
    }
    count
}
// count straight edged squares from fixed start pos x,y
fn count_squares_from1(bf: &BitForest, (start_x, start_y): (usize, usize)) -> u32 {
    let mut count: u32 = 0;

    // scan top line for 2nd tree
    for x in start_x+1..DIM {
        if !bf[start_y][x] { continue; }

        // now check downward for two matching trees
        let edgelen = x - start_x;
        let y = start_y + edgelen;
        if y >= DIM { continue; }

        if bf[y][start_x] && bf[y][x] {
            count += 1;
        }
    }
    count
}

// part 2, with rotation
fn count_all_squares2(bf: &BitForest) -> u32 {
    let mut count: u32 = 0;
    for y in 0..DIM {
        for x in 0..DIM {
            if !bf[y][x] { continue; }
            count += count_squares_from2(bf, (x, y));
        }
    }
    count
}
// count possibly rotated squares from fixed start pos x,y
fn count_squares_from2(bf: &BitForest, (start_x, start_y): (usize, usize)) -> u32 {
    let mut count: u32 = 0;

    // for rotation we check some more lines, the range depends on start_x
    // top left can only have offset=edge_y=0
    // the loop checks all possible edges as vectors (edge_x, edge_y)
    for edge_y in 0..start_x+1 {
        // scan top line for 2nd tree
        for edge_x in 1..(DIM-start_x) {
            // upper right tree
            let ur_y = start_y + edge_y;
            let ur_x = start_x + edge_x;
            if ur_y >= DIM || !bf[ur_y][ur_x] { continue; }

            // top line is vec (edge_x, edge_y),
            // now downward vec is (-edge_y, -edge_x)

            // lower left tree
            let ll_x = start_x - edge_y;
            let ll_y = start_y + edge_x;
            // lower right tree
            let le_x = ll_x + edge_x;
            let le_y = ll_y + edge_y;

            if le_x < DIM && le_y < DIM && bf[ll_y][ll_x] && bf[le_y][le_x] {
                count += 1;
            }
        }
    }
    count
}

fn solve_part1(input_text: String) -> String {
    count_all_squares1(&read_input(input_text)).to_string()
}

fn solve_part2(input_text: String) -> String {
    count_all_squares2(&read_input(input_text)).to_string()
}


pub fn solve() {
    let input_text = helper::fetch_cache_input_text(2026, 3).expect("Could not fetch input");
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
.##..
.##.#
.....
#.##.
..##.
",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let result = solve_part1(example_text());
        assert_eq!(result, "2");
    }

    #[test]
    fn test_part1a() {
        let result = solve_part1("\
#.#.#
.....
#.#.#
.....
#.#.#
".to_string());
        assert_eq!(result, "5");
    }
    #[test]
    fn test_part1b() {
        let result = solve_part1("\
#####
#####
#####
#####
#####
".to_string());
        assert_eq!(result, "30");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2("\
#...#
.....
.....
.....
#...#
".to_string());
        assert_eq!(result, "1");
    }

    #[test]
    fn test_part2a() {
        let result = solve_part2("\
..#..
.....
#...#
.....
..#..
".to_string());
        assert_eq!(result, "1");
    }
    #[test]
    fn test_part2b() {
        let result = solve_part2("\
#.###
.##.#
##.##
.#.#.
.##.#
".to_string());
        assert_eq!(result, "5");
    }
}
