use pathfinding::grid::Grid;
use winnow::{
    Parser as _, Result,
    ascii::line_ending,
    combinator::{repeat, separated},
    token::one_of,
};

use crate::days::Day;

const GRID_SIZE: usize = 141;

fn parse_row(input: &mut &str) -> Result<Vec<char>> {
    repeat(1.., one_of(('.', '#'))).parse_next(input)
}

pub struct Day03;

impl Day for Day03 {
    type Input = Grid;

    fn parser(input: &mut &str) -> Result<Self::Input> {
        let table: Vec<Vec<_>> = separated(1.., parse_row, line_ending).parse_next(input)?;
        let mut grid = Grid::new(GRID_SIZE, GRID_SIZE);
        for (y, row) in table.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                if cell == &'#' {
                    grid.add_vertex((x, y));
                }
            }
        }
        Ok(grid)
    }

    type Output1 = usize;

    fn part_1(grid: &Self::Input) -> Self::Output1 {
        let mut total = 0;
        for (x, y) in grid.iter() {
            // x, y is the top-left corner
            if x == GRID_SIZE - 1 || y == GRID_SIZE - 1 {
                // can't possibly be the top-left corner of a square
                continue;
            }
            for x2 in (x + 1)..GRID_SIZE {
                if !grid.has_vertex((x2, y)) {
                    continue;
                }
                // x2, y is the top-right corner
                let side = x2 - x;
                let y2 = y + side;
                if !grid.has_vertex((x2, y2)) {
                    continue;
                }
                if !grid.has_vertex((x, y2)) {
                    continue;
                }
                // we have a square!
                total += 1;
            }
        }
        total
    }

    type Output2 = usize;

    fn part_2(grid: &Self::Input) -> Self::Output2 {
        let mut total = 0;
        for (x, y) in grid.iter() {
            // x, y is the top(-left) corner
            let rank = y * GRID_SIZE + x;
            // let's find a suitable (top-)right corner
            for (x2, y2) in grid.iter() {
                if y2 * GRID_SIZE + x2 <= rank {
                    // ignore previously seen positions
                    continue;
                }
                if x2 <= x {
                    continue;
                }
                let dx = x2 - x;
                let dy = y2 - y; // y2 is necessarily larger or equal to y
                // check left corner
                let Some(x3) = x.checked_sub(dy) else {
                    continue;
                };
                if !grid.has_vertex((x3, y + dx)) {
                    continue;
                }
                // check bottom corner
                let Some(x4) = x2.checked_sub(dy) else {
                    continue;
                };
                if !grid.has_vertex((x4, y2 + dx)) {
                    continue;
                }
                // we have a square!
                total += 1;
            }
        }
        total
    }
}
