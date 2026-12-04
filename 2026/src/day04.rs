use std::time::Instant;
use crate::helper;
use itertools::Itertools;

/* the description for part 2 leads to a much better algorithm than my previous brute force

the example long barcode requires 16 instructions, because we can wrap it like this,
aligning on the fixed chars:
rro???g?g?????r?
??????g???yy?v?o
???vb?g???y??v?o
r????r?o????????
r??v?r

then we can combine the lines and eliminate most of the wildcards:
rrovbrgog?yy?vro

for the remaining wildcards we do not even have to compute a value. any colour will match.
*/

fn instructions2(in_chars: Vec<char>) -> Vec<char> {
    let mut instr: Vec<char> = in_chars.clone();  // sane default, if we do not find anything shorter
    'chunk: for chunksize in 1..in_chars.len() {
        let mut gen_barcode: Vec<char> = Vec::with_capacity(chunksize);
        let chunks = in_chars.chunks(chunksize).collect_vec();
        for i in 0..chunksize {
            // assume we write the code down, one line per chunk,
            // then this checks each "column" to determine its character instruction
            let realchars = chunks.iter()
                .map(|&chunk| if i < chunk.len() { chunk[i] } else { '?' } )
                .filter(|&c| c != '?')
                .sorted()
                .dedup()
                .collect_vec();
            match realchars.len() {
                0 => gen_barcode.push('?'),  // no real chars at pos
                1 => gen_barcode.push(*realchars.first().unwrap()),  // one real char at pos
                _ => continue 'chunk,  // contradicting chars, invalid chunksize
            }
        }
        // found valid chunksize
        instr = gen_barcode;
        break
    }
    instr
}

fn solve_part1(input_text: String) -> String {
    let counters: Vec<usize> = input_text.trim().lines().map(|line| {
        let in_chars = line.chars().collect::<Vec<char>>();
        let instr = instructions2(in_chars.clone());
        // println!("{} <- {}", &in_chars.clone().into_iter().collect::<String>(), &instr.clone().into_iter().collect::<String>());
        instr.len()
    }).collect();
    counters.iter().sum::<usize>().to_string()
}

fn solve_part2(input_text: String) -> String {
    let in_chars = input_text.replace("\n", "").chars().collect::<Vec<char>>();
    let instr: Vec<char> = instructions2(in_chars);
    instr.len().to_string()
}

pub fn solve() {
    let input_text = helper::fetch_cache_input_text(2026, 4).expect("Could not fetch input");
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
        "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1a() {
        assert_eq!(solve_part1("rgbrgbrgbr".to_string()), "3");
    }
    #[test]
    fn test_part1b() {
        assert_eq!(solve_part1("?rv".to_string()), "2");
    }
    #[test]
    fn test_part1c() {
        assert_eq!(solve_part1("o??v???y".to_string()), "5");
    }
    #[test]
    fn test_part1d() {
        assert_eq!(solve_part1("??bg?v??".to_string()), "4");
    }
    #[test]
    fn test_part1e() {
        assert_eq!(solve_part1("??b?????".to_string()), "1");
    }
    #[test]
    fn test_part1f() {
        assert_eq!(solve_part1("???".to_string()), "1");
    }

    #[test]
    fn test_part2() {
        let doc = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";
        assert_eq!(solve_part2(doc.to_string()), "16");
    }
}
