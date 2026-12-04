use crate::helper;
use itertools::{repeat_n, Itertools};

const COLOURS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

// find and remove repeating patterns
fn shorten(mut chars: Vec<char>) -> Vec<char> {
    'int: for interval in 1..chars.len() {
        for i in 0..chars.len() {
            if chars[i] != '?' && chars[i] != chars[i % interval] {
                continue 'int  // mismatch, try next interval
            }
        }
        // all chars match -> found interval
        chars.truncate(interval);
    }
    chars
}

// verify our generated instructions are valid and match the given barcode
fn is_reprint(barcode: &Vec<char>, instructions: &Vec<char>) -> bool {
    let i_len = instructions.len();
    for i in 0..barcode.len() {
        if !COLOURS.contains(&instructions[i % i_len])
            || (barcode[i] != '?' && barcode[i] != instructions[i % i_len]) {
            return false;
        }
    }
    true
}

fn instructions(input_text: Vec<char>) -> Vec<char> {
    let wildcard_count = input_text.iter().filter(|&&c| c == '?').count();
    // first the trivial cases
    if wildcard_count == 0 {  // no wildcards
        return shorten(input_text);
    } else if wildcard_count == input_text.len() {  // all wildcards
        return vec!['r'];
    } else if wildcard_count == input_text.len() - 1 {  // only one non-wildcard
        let real_char = input_text.iter().find(|&&c| c != '?').unwrap();
        return vec![*real_char];
    // } else if wildcard_count == 1 {  // only one wildcard => a special case of the following
    //     let wc_pos = input_text.iter().position(|&c| c == '?').unwrap();
    //     let mut variants = COLOURS.iter()
    //         .map(|&c| {
    //             let mut variant = input_text.clone();
    //             variant[wc_pos] = c;
    //             shorten(variant)
    //         })
    //         .collect::<Vec<_>>();
    //     variants.sort_by_key(|v| v.len());
    //     return variants.first().unwrap().clone();
    }

    // for all other cases: start with brute force,
    // i.e. generate and try all permutations with replacements
    let wc_perms = repeat_n(COLOURS.iter(), wildcard_count).multi_cartesian_product();
    let mut shortest_instr = input_text.clone();
    shortest_instr.push('r'); // just to make the default longer than any real variant
    for mut perm in wc_perms {
        let mut variant = Vec::with_capacity(10);
        for i in 0..input_text.len() {
            if input_text[i] == '?' {
                variant.push(*perm.pop().unwrap());
            } else {
                variant.push(input_text[i]);
            }
        }
        if variant.contains(&'?') {
            panic!("invalid char");
        }
        variant = shorten(variant);
        // println!("{:?} -> {:?}", &perm, &variant);
        if variant.len() < shortest_instr.len() && is_reprint(&input_text, &variant) {
            shortest_instr = variant;
        }
    }
    shortest_instr
}

fn solve_part1(input_text: String) -> String {
    let counters: Vec<usize> = input_text.trim().lines().map(|line| {
        let in_chars = line.chars().collect::<Vec<char>>();
        let instr = instructions(in_chars.clone());
        // println!("{} <- {}", &in_chars.clone().into_iter().collect::<String>(), &instr.clone().into_iter().collect::<String>());
        // if !is_reprint(&in_chars, &instr) {panic!("mismatch")};  // redundant check
        instr.len()
    }).collect();
    counters.iter().sum::<usize>().to_string()
}

/* the description for part 2 leads to a much better algorithm.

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
    let mut instr: Vec<char> = vec![];

    'chunk: for chunksize in 1..in_chars.len() {
        let mut gen_barcode: Vec<char> = Vec::with_capacity(chunksize);
        let chunks = in_chars.chunks(chunksize).collect_vec();
        for i in 0..chunksize {
            let chars = chunks.iter()
                .map(|&chunk| if i < chunk.len() { chunk[i] } else { '?' } )
                .collect_vec();
            let mut realchars = chars
                .iter()
                .filter(|&&c| c != '?')
                .collect_vec();
            realchars.sort();
            realchars.dedup();
            match realchars.len() {
                0 => gen_barcode.push('?'),  // no real chars at pos
                1 => gen_barcode.push(**realchars.first().unwrap()),  // one real char at pos
                _ => continue 'chunk,  // contradicting chars, invalid chunksize
            }
        }
        // found valid chunksize
        instr = gen_barcode;
        break
    }
    instr
}

fn solve_part2(input_text: String) -> String {
    let in_chars = input_text.replace("\n", "").chars().collect::<Vec<char>>();
    let instr: Vec<char> = instructions2(in_chars);
    instr.len().to_string()
}


pub fn solve() {
    let input_text = helper::fetch_cache_input_text(2026, 4).expect("Could not fetch input");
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
