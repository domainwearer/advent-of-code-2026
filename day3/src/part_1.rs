pub mod part_1 {
    use crate::*;
    use std::cmp::min;

    pub fn count_squares(grid: &Grid) -> usize {
        let row_max = grid.len();
        let col_max = grid[0].len();
        let mut f = Cursor {    // f for 'focus'
            grid: grid,
            row: 0,
            col: 0
        };

        let mut count = 0;
        for r in 0..row_max {
            for c in 0..col_max {
                f.row = r;
                f.col = c;
                let item = grid[f.row][f.col];
                if item == '#' {
                    //println!("({}, {}) = {}", f.row, f.col, item);
                    let end = min(row_max - f.row, col_max - f.col);
                    for d in 1..end {
                        //println!("d = {d}");
                        if f.is_valid(f.row + d, f.col) && f.is_valid(f.row, f.col + d) && f.is_valid(f.row + d, f.col + d) {
                            let p2 = grid[f.row+d][f.col];
                            let p3 = grid[f.row][f.col+d];
                            let p4 = grid[f.row+d][f.col+d];

                            if p2 == '#' && p3 == '#' && p4 == '#' {
                                count += 1;
                                println!("Square {} - Corners: ({}, {}) and ({}, {})", count, r, c, r+d, c+d);
                            }
                        }
                    }
                }
            }
        }
        count
    }
}
