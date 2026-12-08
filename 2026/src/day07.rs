use std::collections::{HashMap, VecDeque};
use std::collections::hash_map::Entry::{Occupied, Vacant};
use std::time::Instant;
use std::fs::File;
use std::io::Write;
use itertools::Itertools;
use crate::coord2d::Coord2d;
use crate::helper;

// I struggle with part 2 -- so write a graphviz dotfile for visual impression (`neato -Tpng day07.dot -oday07.png`)
fn _dotfile(input_text: &String, filename: &str, known_ids: Vec<&String>) -> std::io::Result<()> {
    let mut outstr: Vec<String> = vec![
        "graph lavaflow {".to_string()
    ];
    for id in known_ids {
        // known positions in grey nodes
        outstr.push(format!("{} [style=filled,color=grey]", *id));
    }
    // manually format the special nodes
    outstr.push("SHOVEL [shape=box,style=filled,color=green]".to_string());
    outstr.push("X [shape=box,style=filled,color=red]".to_string());

    for line in input_text.trim().lines() {
        let words = line.split_whitespace().collect::<Vec<_>>();
        if words[2] == "at" {
            // fixed positions in blue nodes
            let outline = format!("{} [shape=box,style=filled,color=blue];", words[0]);
            outstr.push(outline);
        } else if words[2] == "between" {
            // red lines for 'between' clusters
            outstr.push(format!("{} -- {} [color=red]", words[0], words[3]));
            outstr.push(format!("{} -- {} [color=red]", words[0], words[5]));
            outstr.push(format!("{} -- {} [color=red]", words[3], words[5]));
        } else if words[3] == "from" {
            // from relations with long blue edges (long to distangle the graph somewhat)
            outstr.push(format!("{} -- {} [len=2,style=bold,color=blue]", words[0], words[4]));
        }
    }
    outstr.push("}".to_string());
    let mut file = File::create(filename)?;
    file.write_all(outstr.join("\n").as_bytes())?;
    Ok(())
}

/* given cases:
 *   - A is at x,y
 *   - A is x,y from B
 *   - A is between B and C
 *
 * from that we use a purely geometric construction
 *
 * part 2 observations:
 *   1. some IDs are never in place of A, but occur only as B or C
 *   2. some identities must be derived from
 *      a) A is between B and C
 *      b) A is between C and D
 *      => B = D; or related, A_1 = A_2 the others are the same
 *   3. some identities derive from same vectors, e.g.
 *      A is x,y from B
 *      A is x,y from C
 *      => B = C
 *      note: not implemented, in my data this is not a required inference
 *   4. some identities derive from vectors _and_ between relations, e.g.
 *      A is between B and C
 *      A' is between B' and C'
 *      B' is x,y from B
 *      C is -x,-y from C'
 *      => A' is x,y from A
 */

// encode every line/relation
#[derive(Debug)]
enum Relation {
    At {id: String, pos: Coord2d},
    From {dst: String, vec: Coord2d, src: String},
    Between {a: String, b: String, c: String},  // "geometric" order, NOT text order
}

impl TryFrom<&str> for Relation {
    type Error = ();

    fn try_from(line: &str) -> Result<Self, Self::Error> {
        let words = line.split_whitespace().collect_vec();
        assert_eq!(words[1], "is");
        if words[2] == "at" {
            return Ok(Relation::At{id: words[0].to_string(), pos: Coord2d::from(words[3])})
        } else if words[3] == "from" {
            return Ok(Relation::From{dst: words[0].to_string(), vec: Coord2d::from(words[2]), src: words[4].to_string()})
        } else if words[2] == "between" {
            return Ok(Relation::Between{a: words[3].to_string(), b: words[0].to_string(), c: words[5].to_string()})
        }
        Err(())
    }
}
impl Relation {
    fn read_all(input_text: String) -> Vec<Relation> {
        input_text.trim().lines()
            .map(|line| { Relation::try_from(line).unwrap() })
            .collect()
    }
}

// this is the extended version for part2, I did not save the "simple" version for part1 only
fn get_coordinates(input_text: String, break_on: &str) -> HashMap<String, Coord2d> {
    let relations = Relation::read_all(input_text);
    let mut coords: HashMap<String, Coord2d> = HashMap::new();
    let mut queue: VecDeque<Relation> = VecDeque::new();

    // init step: read all absolute positions
    for relation in relations {
        match relation {
            Relation::At{id, pos} => {
                // println!("{} @ {:?}", id, pos);
                coords.insert(id, pos);
            },
            _ => { queue.push_back(relation); },
        }
    }
    let max_iterations = 10 * queue.len();
    let mut iterations: usize = 0;
    while let Some(relation) = queue.pop_front() {
        if iterations == max_iterations {
            println!("aborting infinite loop, with Iteration {}, coords {}, queue length {}", iterations, coords.len(), queue.len());
            return coords;
        } else {
            iterations += 1;
            if iterations % 500 == 0 {
                println!("Iteration {}, coords {}, queue length {}", iterations, coords.len(), queue.len());
            }
            if coords.contains_key(break_on) {  // shortcut
                return coords;
            }
        }
        match &relation {
            Relation::At{id: _, pos: _} => { panic!("invalid state"); },
            Relation::From{dst, vec, src} => {
                if handle_from(&mut coords, dst, vec, src).is_err()
                    && handle_from_infer_parallel(&mut coords, &mut queue, dst, vec, src).is_err() {
                    // failed to process line, try later
                    queue.push_back(relation);
                    continue;
                }
            },
            Relation::Between{a, b, c} => {
                if handle_between_simple(&mut coords, a, b, c).is_err()
                    && handle_between_infer_a(&mut coords, &mut queue, a, b, c).is_err()
                    && handle_between_infer_id(&mut coords, &mut queue, a, b, c).is_err() {
                    // failed to process line, try later
                    queue.push_back(relation);
                    continue;
                }
            }
        }
    }
    coords
}

fn handle_from(coords: &mut HashMap<String, Coord2d>,
               dst: &String, vec: &Coord2d, src: &String,
) -> Result<(), ()> {
    if coords.contains_key(src) {
        let pos = coords.get(src).unwrap();
        let dst_pos = pos + *vec;
        // println!("{} @ {:?}, from {} + {:?}", dst, dst_pos, src, vec);
        coords.insert(dst.clone(), dst_pos);
        Ok({})
    } else if coords.contains_key(dst) {
        let pos = coords.get(dst).unwrap();
        let src_pos = pos - *vec;
        // println!("{} @ {:?}, from {} - {:?}", src, src_pos, dst, vec);
        coords.insert(src.clone(), src_pos);
        Ok({})
    } else {
        Err({})
    }
}

// inference if two between lines have different A, but same rest
fn handle_from_infer_parallel(
    coords: &mut HashMap<String, Coord2d>,
    queue: &mut VecDeque<Relation>,
    dst: &String, vec: &Coord2d, src: &String,
) -> Result<(), ()> {
    /* try to handle observation 4, with:
     *
     *   A1 -- B1 -- C1
     *    \     \     \
     *     \     \     \
     *      A2 -- B2 -- C2
     *
     */
    // we have one Relation::From, so first find another From with the opposite vector
    let a1 = src;
    let a2 = dst;
    let vec_inverse = vec.inverse(); // vec from a2 to a1 (and c2 to c1, b2 to b2)
    let query = queue.iter().enumerate()
        .find(|(_index, relation)| {
            match relation {
                Relation::From { dst: _, vec: other_vec, src: _ } =>
                    *other_vec == vec_inverse,
                _ => false,
            }
        });
    if query.is_none() {
        return Err({});
    }
    let (index0, Relation::From { dst: c1, vec: _, src: c2 }) = query.unwrap()
      else { panic!("invalid state") };
    // at this point we found two opposite vectors A1->A2 and C2->C1 (~ the vertical outer edges)
    // now look for two Between relations with A1/C1 and A2/C2 (~ the horizontal edges)
    let query1 = queue.iter().enumerate()
        .find(|(_index, relation)| {
            match relation {
                Relation::Between { a, b: _, c } =>
                    (a == a1) && (c == c1) || (c == a1) && (a == c1),
                _ => false,
            }
        });
    let query2 = queue.iter().enumerate()
        .find(|(_index, relation)| {
            match relation {
                Relation::Between { a, b: _, c } =>
                    (a == a2) && (c == c2) || (c == a2) && (a == c2),
                _ => false,
            }
        });
    if query1.is_none() || query2.is_none() {
        return Err({});
    }
    let (index1, Relation::Between {a: _, b: b1, c: _}) = query1.unwrap()
      else { panic!("invalid state") };
    let (index2, Relation::Between {a: _, b: b2, c: _}) = query2.unwrap()
      else { panic!("invalid state") };

    if coords.contains_key(b1) {
        let pos_b1 = coords.get(b1).unwrap();
        let pos_b2 = pos_b1 + *vec;
        checked_insert(coords, b2.clone(), pos_b2);
    } else if coords.contains_key(b2) {
        let pos_b2 = coords.get(b2).unwrap();
        let pos_b1 = pos_b2 + vec_inverse;
        checked_insert(coords, b1.clone(), pos_b1);
    } else {
        // found nodes, but no position yet
        return Err({});
    }
    let mut to_remove_indices = vec![index0, index1, index2];
    to_remove_indices.sort();
    to_remove_indices.reverse();
    for i in to_remove_indices {
        queue.remove(i);
    }
    Ok({})
}
// the simple between case, with two known and one unknown
fn handle_between_simple(coords: &mut HashMap<String, Coord2d>,
                         a: &String, b: &String, c: &String,
) -> Result<(), ()> {
    if coords.contains_key(a) && coords.contains_key(c) {
        let pos_a = *coords.get(a).unwrap();
        let pos_c = *coords.get(c).unwrap();
        let pos_b = Coord2d { x: (pos_a.x + pos_c.x) / 2, y: (pos_a.y + pos_c.y) / 2 };
        // println!("{} @ {:?}, between {} @ {:?} and {} @ {:?}", b, pos_b, a, pos_a, c, pos_c);
        coords.insert(b.clone(), pos_b);
        Ok({})
    } else if coords.contains_key(a) && coords.contains_key(b) {
        let pos_a = *coords.get(a).unwrap();
        let pos_b = *coords.get(b).unwrap();
        let pos_c = pos_b + (pos_b - pos_a);
        // println!("{} @ {:?}, between {} @ {:?} and {} @ {:?}", c, pos_c, b, pos_b, a, pos_a);
        coords.insert(c.clone(), pos_c);
        Ok({})
    } else if coords.contains_key(b) && coords.contains_key(c) {
        let pos_b = *coords.get(b).unwrap();
        let pos_c = *coords.get(c).unwrap();
        let pos_a = pos_b + (pos_b - pos_c);
        // println!("{} @ {:?}, between {} @ {:?} and {} @ {:?}", a, pos_a, c, pos_c, b, pos_b);
        coords.insert(a.clone(), pos_a);
        Ok({})
    } else {
        Err({})
    }
}

// inference if two between lines have the same A
fn handle_between_infer_a(coords: &mut HashMap<String, Coord2d>,
                          queue: &mut VecDeque<Relation>,
                          a: &String, b: &String, c: &String,
) -> Result<(), ()> {
/* call this if we have:
 *  B is between A and C
 *  B is between D and E
 *
 * this function checks if two of {A,C,D,E} are the same and if we know one position to infer the other one
 */
    let query = queue.iter().enumerate()
        .find(|(_, relation)| {
            match relation {
                Relation::Between {a: _, b: b2, c: _} => b == b2,
                _ => false,
            }
        });
    if let Some((index, Relation::Between {a: d, b: _, c: e})) = query {
        let known: &str;
        let unknown: &str;
        if        coords.contains_key(a) && c == d {
            known = a;
            unknown = e;
        } else if coords.contains_key(a) && c == e {
            known = a;
            unknown = d;
        } else if coords.contains_key(c) && a == e {
            known = c;
            unknown = d;
        } else if coords.contains_key(c) && a == d {
            known = c;
            unknown = e;
        } else if coords.contains_key(d) && a == e {
            known = d;
            unknown = c;
        } else if coords.contains_key(d) && c == e {
            known = d;
            unknown = a;
        } else if coords.contains_key(e) && a == d {
            known = e;
            unknown = c;
        } else if coords.contains_key(e) && c == d {
            known = e;
            unknown = a;
        } else {
            // positions not yet known, or no identity found
            return Err({})
        }
        infer_copy(coords, known, unknown);
        queue.remove(index);  // remove both lines from queue
        return Ok({})
    }
    Err({})
}


// inference if two between lines have different A, but same rest
fn handle_between_infer_id(coords: &mut HashMap<String, Coord2d>,
                          queue: &mut VecDeque<Relation>,
                          a: &String, b: &String, c: &String,
) -> Result<(), ()> {
/* check for
 *  B is between A and C
 *  D is between A and C
 * => infer B=D
 */
    let query = queue.iter().enumerate()
        .find(|(_, relation)| {
            match relation {
                Relation::Between { a: a1, b: _, c: c1 } =>
                    (a == a1 && c == c1) || (a == c1 && c == a1),
                _ => false,
            }
        });
    if let Some((index, Relation::Between {a: _, b: d, c: _})) = query {
        return if coords.contains_key(b) {
            infer_copy(coords, b, d);
            queue.remove(index);
            Ok(())
        } else if coords.contains_key(d) {
            infer_copy(coords, d, b);
            queue.remove(index);
            Ok(())
        } else {
            // found equality, but position still unknown
            Err({})
        }
    }
    Err({})
}

fn infer_copy(coords: &mut HashMap<String, Coord2d>, known: &str, unknown: &str) {
    // unnecessary helper func to have the same debug output in all cases/branches
    checked_insert(coords, unknown.to_string(), *coords.get(known).unwrap());
    // println!("inferred {} ({}) from {} ({})",
    //          unknown, coords.get(unknown).unwrap(),
    //          known, coords.get(known).unwrap());
}

fn checked_insert(coords: &mut HashMap<String, Coord2d>, key: String, val: Coord2d) {
    // unnecessary check for contradicting data
    let entry = coords.entry(key.clone());
    match entry {
        Occupied(e) => {
            let old = e.get();
            if *old != val {
                panic!("update conflict for key {}: {} != {}", key, old, val);
            }
        }
        Vacant(e) => { e.insert(val); }
    }
}

fn solve_part1(input_text: String) -> String {
    let coords = get_coordinates(input_text, "SHOVEL");
    coords["SHOVEL"].to_string()
}

fn solve_part2(input_text: String) -> String {
    let coords = get_coordinates(input_text.clone(), "X");
    _dotfile(&input_text, "day07.dot", coords.keys().collect_vec()).expect("cannot write file");
    if coords.contains_key("X") {
        coords.get("X").unwrap().to_string()
    } else {
        "not found".to_string()
    }
}

pub fn solve() {
    let input_text = helper::fetch_cache_input_text(2026, 7)
        .expect("Could not fetch input");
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
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(solve_part1(example_text()), "10185,13797");
    }

    #[test]
    fn coord_signs() {
        let pos = Coord2d{x: 5, y: -5};
        assert_eq!(pos.to_string_with_signs(), "+5,-5");
        assert_eq!(pos.inverse().to_string_with_signs(), "-5,+5");
    }
    // no example for part 2
}
