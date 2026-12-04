// ADVENT OF CODE 2026
// Day 3 - Foggy Forest
// Written by domainwearer (email protected) using vim

// EXTERNAL SOURCES CONSULTED:
// - Rust by Example (https://doc.rust-lang.org/stable/rust-by-example/)
// - Rust std library docs (https://doc.rust-lang.org/stable/std/)
// - The Rust Programming Language (https://doc.rust-lang.org/stable/book)
// - StackOverflow

// NO AI WAS USED IN THE WRITING OF THIS PROGRAM
//
// It's nice to use the ancient 2010s method of "web search and click 
// on the first StackOverflow link" once in a while. It's slower and 
// a little more depth-first, but it keeps your brain in a technical 
// problem-solving mode for longer, which feels nice.
//
// Not against the use of AI for coding in general though.

// TURN THIS OFF WHEN YOU'RE DONE
#![allow(unused)]

use std::path::Path;
use std::fs::File;
use std::io::{prelude::*, BufReader};


// Type alias for nested vecs
//      itemtype: char (we only need to keep track of '.' and '#')
type Grid = Vec<Vec<char>>;

// Keeps track of the current row and column
//      - type usize because coordinates cannot be negative
struct Cursor<'a> {
    grid: &'a Grid,
    row: usize,
    col: usize,
}

impl Cursor<'_> {
    // Check if a given coordinate is valid
    fn is_valid(&self, row: usize, col: usize) -> bool {
        let row_max = self.grid.len();
        let col_max = self.grid[0].len();
        if (col < col_max && row < row_max) {
            return true;
        }
        false
    }
}

mod part_1;
use crate::part_1::part_1::count_squares;

fn main() {
    let path = Path::new("../inputs/day3/input.txt");
    let grid = parse_input(&path);

    let count = count_squares(&grid);
    println!("squares count = {count}");
}

// Input format:
//      a 2D grid of '.' and '#' chars
fn parse_input(path: &Path) -> Grid {
    let reader = BufReader::new(File::open(path).expect("Error: file not found!"));
    let mut grids: Vec<Grid> = Vec::new();

    let mut grid = Grid::new();
    for res in reader.lines() {
        let line = res.expect("Error: Could not read line");
        grid.push(line.chars().collect());
    }
    grid
}

#[cfg(test)]
mod tests {
    use super::*;

    // Input format:
    //      a list of 2D char grids separated by line breaks
    fn parse_examples(path: &Path) -> Vec<Grid> {
        let reader = BufReader::new(File::open(path).expect("Error: file not found!"));
        let mut grids: Vec<Grid> = Vec::new();

        let mut grid = Grid::new();
        for res in reader.lines() {
            let line = res.expect("Error: Could not read line");
            if line == String::from("") {
                // Make a new Grid on line break
                grids.push(grid);
                grid = Grid::new();
                continue;
            }
            grid.push(line.chars().collect());
        }
        grids
    }

    use crate::part_1::part_1::count_squares;
    #[test]
    fn toy_examples_1() {
        let path = Path::new("../inputs/day3/toy_examples.txt");
        let grids = parse_examples(&path);

        let results = [1, 1, 1, 1, 2, 2, 2, 2, 5, 30];

        for i in 0..grids.len() {
            println!("{:?}", grids[i]);
            let count = count_squares(&grids[i]);
            assert_eq!(results[i], count);
        }
    }
}
