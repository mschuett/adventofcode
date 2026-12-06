use std::collections::{HashMap, HashSet};
use std::time::Instant;
use std::fs::File;
use std::io::Write;
use itertools::{repeat_n, Itertools};
use crate::helper;

// input parsing
fn read_graph(input_text: String) -> HashMap<u16,Vec<u16>> {
    let mut init_lights: HashMap<u16,Vec<u16>> = HashMap::new();
    for line in input_text.trim().lines() {
        let (left, right) = line.split_once("-").unwrap();
        let id: u16 = left.parse().unwrap();
        let connections: Vec<u16> = right.split(",").map(|s| s.parse().unwrap()).collect();
        init_lights.insert(id, connections);
    }
    // add implicit links for all directions
    let mut lights = init_lights.clone();
    for id in init_lights.keys() {
        let connections = init_lights.get(id).unwrap();
        for connection in connections {
            lights.entry(*connection).or_insert(Vec::new());
            lights.entry(*connection).and_modify(|v| v.push(*id));
        }
    }
    lights
}

// write a graphviz dotfile for visual impression (`neato -Tpng day06.dot -oday06.png`)
fn _dotfile(lights: &HashMap<u16,Vec<u16>>, filename: &str) -> std::io::Result<()> {
    let mut outstr: Vec<String> = vec!["graph lights {".to_string()];
    for id in lights.keys() {
        let line = format!("\"{}\" -- {{ {} }}", id,
                           lights.get(id).unwrap().iter().map(|id| format!("\"{}\"", id)).join(" "));
        outstr.push(line);
    }
    outstr.push("}".to_string());
    let mut file = File::create(filename)?;
    file.write_all(outstr.join("\n").as_bytes())?;
    Ok(())
}

fn find_corners(lights: &HashMap<u16,Vec<u16>>) -> Vec<u16> {
    let mut corners: Vec<u16> = Vec::new();
    for id in lights.keys() {
        let connections = lights.get(id).unwrap();
        if connections.len() == 2 {
            corners.push(*id);
        }
    }
    assert_eq!(4, corners.len());
    corners.sort();
    corners
}

fn find_middle(lights: &HashMap<u16,Vec<u16>>) -> u16 {
    // first find the cornes of a grid,
    // then the middle is the node with the equal max distance to all corners
    // approach: sweep the grid from the corners to the center
    let corners = find_corners(lights);
    let mut visited: HashSet<u16> = HashSet::new();
    let mut current_front: [HashSet<u16>; 4] = [HashSet::new(), HashSet::new(), HashSet::new(), HashSet::new()];
    for i in 0..4 {
        current_front[i].insert(corners[i]);
    }
    loop {
        for i in 0..4 {
            let old_front = &current_front[i];
            let mut new_front: HashSet<u16> = HashSet::new();
            for id in old_front {
                visited.insert(*id);
                let connections = lights.get(id).unwrap();
                for connection in connections {
                    if !visited.contains(connection) {
                        new_front.insert(*connection);
                    }
                }
            }
            current_front[i] = new_front;
        }
        // check if we have the middle, should be in all fronts at the same time
        // I guess I do not really understand Rust's sets, there should be an easier way to intersect them :(
        let inter_a = current_front[0].intersection(&current_front[1]);
        let inter_b = current_front[2].intersection(&current_front[3]);
        for x in inter_a {
            if inter_b.clone().contains(x) {
                return *x
            }
        }
    }
}

fn solve_part1(input_text: String) -> String {
    let lights = read_graph(input_text);
    //_dotfile(&lights, "day06.dot").expect("cannot write file");
    find_middle(&lights).to_string()
}

fn get_coordinate_of(grid: &Vec<Vec<u16>>, gridsize: usize, x: u16) -> Option<(i16,i16)> {
    for row in 0..gridsize {
        for col in 0..gridsize {
            if grid[row][col] == x {
                return Some((row as i16, col as i16))
            }
        }
    }
    None
}

// copied from https://compilebytes.com/problems/rotate-a-matrix/rust
fn rotate(mut matrix: Vec<Vec<u16>>) -> Vec<Vec<u16>> {
    let n = matrix.len();
    for i in 0..n {
        for j in i + 1..n {
            // above the diagonal only: rows i < j live in different halves
            let (upper, lower) = matrix.split_at_mut(j);
            std::mem::swap(&mut upper[i][j], &mut lower[0][i]);
        }
    }
    for row in matrix.iter_mut() {
        row.reverse();
    }
    matrix
}

fn flip(mut matrix: Vec<Vec<u16>>) -> Vec<Vec<u16>> {
    let n = matrix.len();
    for i in 0..n/2 {
        matrix.swap(i, n-i-1);
    }
    matrix
}



fn solve_part2(input_text: String, required: [(i16,i16); 3], wanted_value: u16) -> String {
    let lights = read_graph(input_text);
    let corners = find_corners(&lights);
    let gridsize = lights.keys().len().isqrt();
    println!("Grid size: {}, corners: {:?}", gridsize, corners);

    // construct a coordinate grid from the outside, row after row
    // lowest valued corner becomes pos 0,0
    // from this first corner "follow" the edge and collect all nodes with only three connections
    let mut grid: Vec<Vec<u16>> = repeat_n(Vec::with_capacity(gridsize), gridsize).collect();
    let mut next = corners[0];
    grid[0].push(next);
    loop {
        let connections = lights.get(&next).unwrap();
        next = *connections.iter()
            .filter(|&id| lights.get(id).unwrap().len() < 4 && !grid[0].contains(id)).last().unwrap();
        grid[0].push(next);
        if corners.contains(&next) {
            break // completed the first row
        }
    }
    assert_eq!(gridsize, grid[0].len());

    // now follow that pattern for the full grid
    for row in 1..gridsize {
        let prev_row = row-1;
        let prev_start_node = grid[prev_row][0];
        let connections = lights.get(&prev_start_node).unwrap();
        let edge_node = *connections.iter().filter(|&x|
            !grid[prev_row].contains(x)
            && (prev_row < 1 || !grid[prev_row-1].contains(x))
        ).last().unwrap();
        grid[row].push(edge_node);
        let mut next = edge_node;

        // fill row
        for col in 1..gridsize {
            let connections_row = lights.get(&next).unwrap();
            let connections_col = lights.get(&grid[prev_row][col]).unwrap();
            next = *connections_row.iter().filter(|&x|
                !grid[prev_row].contains(x)
                && connections_col.contains(x)
            ).last().expect("no conn intersection?");
            grid[row].push(next);
        }
    }

    // now we have _some_ coordinate system, and have to transform it into the desired one
    // a) with rotation, then
    // b) with x/y offsets
    let offset_x;
    let offset_y;

    for i in 0..9 {
        // println!("{}\n-----------", grid.iter().map(|line|
        //     format!("{}", line.iter().map(|x|
        //         format!("{:6}", x)
        //     ).collect_vec().join(""))
        // ).collect_vec().join("\n"));

        // use i16 so we do not have to handle underflows/invalid negative values/etc.
        let coords: [(i16,i16); 3] = [
            get_coordinate_of(&grid, gridsize, 1).unwrap(),
            get_coordinate_of(&grid, gridsize, 2).unwrap(),
            get_coordinate_of(&grid, gridsize, 3).unwrap(),
        ];
        if (coords[1].1 - coords[0].1) == (required[1].1 - required[0].1)
            && (coords[1].0 - coords[0].0) == (required[1].0 - required[0].0)
            && (coords[2].1 - coords[1].1) == (required[2].1 - required[1].1)
            && (coords[2].0 - coords[1].0) == (required[2].0 - required[1].0) {

            // found the correct rotation/orientation, now get offsets
            offset_x = required[0].0 - coords[0].0;
            offset_y = required[0].1 - coords[0].1;
            assert_eq!(offset_x, required[1].0 - coords[1].0);
            assert_eq!(offset_x, required[2].0 - coords[2].0);
            assert_eq!(offset_y, required[1].1 - coords[1].1);
            assert_eq!(offset_y, required[2].1 - coords[2].1);

            let wanted_coord = get_coordinate_of(&grid, gridsize, wanted_value).unwrap();
            return format!("{},{}", wanted_coord.0 + offset_x, wanted_coord.1 + offset_y);
        }
        if i == 4 {
            // if we have no correct rotation, then we need to flip or mirror the grid
            // (not required for my input data, only for the test example)
            grid = flip(grid)
        } else {
            grid = rotate(grid);
        }
    }
    panic!("could not find correct rotation")
}

pub fn solve() {
    let input_text = helper::fetch_cache_input_text(2026, 6).expect("Could not fetch input");
    let _ = example_text();

    let start = Instant::now();
    let solution1 = solve_part1(input_text.clone());
    let end1 = Instant::now();
    let solution2 = solve_part2(input_text, [(47,30),(29,59),(56,35)], 2026);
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
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(solve_part1(example_text()), "6");
    }

    #[test]
    fn test_part2() {
        assert_eq!(solve_part2(example_text(), [(11,20),(10,22),(12,20)], 7), "12,22");
    }
}
