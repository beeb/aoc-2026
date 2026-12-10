use std::{
    collections::{BTreeMap, VecDeque},
    fmt,
    ops::{Deref, DerefMut},
};

use derive_more::Display;
use itertools::Itertools as _;
use winnow::{
    Parser as _, Result,
    ascii::newline,
    combinator::{repeat, separated},
    token::none_of,
};

use crate::days::Day;

const GRID_SIZE: usize = if cfg!(test) { 10 } else { 140 };
/// TOP, RIGHT, BOTTOM, LEFT
const DIRS: [(isize, isize); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
const TRACES: [TraceTile; 6] = [
    TraceTile::Horizontal,
    TraceTile::Vertical,
    TraceTile::TopRight,
    TraceTile::TopLeft,
    TraceTile::BottomRight,
    TraceTile::BottomLeft,
];

#[derive(Debug, Display, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tile {
    #[display("#")]
    Obstruction,
    Trace(TraceTile),
}

impl Tile {
    fn base_time(&self) -> usize {
        match self {
            Tile::Obstruction => 0,
            Tile::Trace(trace_tile) => trace_tile.base_time(),
        }
    }
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '#' => Self::Obstruction,
            c => Self::Trace(TraceTile::from(c)),
        }
    }
}

#[derive(Debug, Display, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TraceTile {
    #[display(".")]
    Damaged,
    #[display("-")]
    Horizontal,
    #[display("|")]
    Vertical,
    #[display("L")]
    TopRight,
    #[display("J")]
    TopLeft,
    #[display("F")]
    BottomRight,
    #[display("7")]
    BottomLeft,
}

impl TraceTile {
    fn base_time(&self) -> usize {
        match self {
            TraceTile::Damaged => 0,
            TraceTile::Horizontal => 3,
            TraceTile::Vertical => 2,
            TraceTile::TopRight => 11,
            TraceTile::TopLeft => 13,
            TraceTile::BottomRight => 5,
            TraceTile::BottomLeft => 7,
        }
    }

    /// Whether the tile connects towards the top, right, bottom and left
    fn connections(self) -> [bool; 4] {
        match self {
            TraceTile::Damaged => [false; 4],
            TraceTile::Horizontal => [false, true, false, true],
            TraceTile::Vertical => [true, false, true, false],
            TraceTile::TopRight => [true, true, false, false],
            TraceTile::TopLeft => [true, false, false, true],
            TraceTile::BottomRight => [false, true, true, false],
            TraceTile::BottomLeft => [false, false, true, true],
        }
    }
}

impl From<char> for TraceTile {
    fn from(value: char) -> Self {
        match value {
            '.' => Self::Damaged,
            '-' => Self::Horizontal,
            '|' => Self::Vertical,
            'F' => Self::BottomRight,
            '7' => Self::BottomLeft,
            'L' => Self::TopRight,
            'J' => Self::TopLeft,
            _ => unreachable!("bad tile"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pos {
    x: usize,
    y: usize,
}

impl Pos {
    fn damaged_neighbors(self, grid: &Grid) -> Vec<Self> {
        let mut out = Vec::new();
        for (dx, dy) in DIRS {
            let Some(x) = self.x.checked_add_signed(dx) else {
                continue;
            };
            let Some(y) = self.y.checked_add_signed(dy) else {
                continue;
            };
            let Some(Tile::Trace(TraceTile::Damaged)) = grid.get(&(x, y).into()) else {
                continue;
            };
            out.push(Pos { x, y });
        }
        out
    }

    fn neighbors(self, grid: &Grid) -> [Option<&Tile>; 4] {
        let mut out = [None; 4];
        for (i, (dx, dy)) in DIRS.into_iter().enumerate() {
            let Some(x) = self.x.checked_add_signed(dx) else {
                continue;
            };
            let Some(y) = self.y.checked_add_signed(dy) else {
                continue;
            };
            out[i] = grid.get(&(x, y).into());
        }
        out
    }

    fn infer(self, grid: &Grid) -> Option<TraceTile> {
        let connection_required: Vec<_> = (self.neighbors(grid).into_iter().zip([2, 3, 0, 1]))
            .map(|(n, opposite)| match n {
                Some(Tile::Trace(TraceTile::Damaged)) => None,
                Some(Tile::Trace(t)) => Some(t.connections()[opposite]),
                Some(Tile::Obstruction) | None => Some(false),
            })
            .collect();
        TRACES
            .into_iter()
            .filter(|trace| {
                (trace.connections().into_iter().zip(&connection_required)).all(
                    |(has_connection, needs_connection)| {
                        needs_connection.is_none_or(|n| n == has_connection)
                    },
                )
            })
            .exactly_one()
            .ok()
    }

    fn position_factor(&self) -> usize {
        self.y + 1 + self.x * 1000
    }
}

impl From<(usize, usize)> for Pos {
    fn from(value: (usize, usize)) -> Self {
        Self {
            x: value.0,
            y: value.1,
        }
    }
}

#[derive(Clone)]
pub struct Grid(BTreeMap<Pos, Tile>);

impl Grid {
    fn fill_part1(&mut self) {
        let mut candidates = VecDeque::new();
        for (pos, tile) in &self.0 {
            if matches!(tile, Tile::Trace(TraceTile::Damaged)) {
                candidates.push_back(*pos);
            }
        }
        while let Some(pos) = candidates.pop_front() {
            let Some(inferred) = pos.infer(self) else {
                continue;
            };
            self.0.insert(pos, Tile::Trace(inferred));
            for damaged in pos.damaged_neighbors(self) {
                if !candidates.contains(&damaged) {
                    candidates.push_back(damaged);
                }
            }
        }
    }
}

impl fmt::Debug for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for y in 0..GRID_SIZE {
            for x in 0..GRID_SIZE {
                write!(f, "{}", self.0.get(&(x, y).into()).unwrap())?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl Deref for Grid {
    type Target = BTreeMap<Pos, Tile>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Grid {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

fn parse_line(input: &mut &str) -> Result<Vec<Tile>> {
    repeat(1.., none_of(['\n']).map(|c: char| Tile::from(c))).parse_next(input)
}

pub struct Day09;

impl Day for Day09 {
    type Input = Grid;

    fn parser(input: &mut &str) -> Result<Self::Input> {
        let grid: Vec<_> = separated(1.., parse_line, newline).parse_next(input)?;
        let mut out = BTreeMap::new();
        for (y, row) in grid.into_iter().enumerate() {
            for (x, tile) in row.into_iter().enumerate() {
                out.insert((x, y).into(), tile);
            }
        }
        Ok(Grid(out))
    }

    type Output1 = usize;

    fn part_1(input: &Self::Input) -> Self::Output1 {
        let mut grid = input.clone();
        grid.fill_part1();
        grid.iter()
            .map(|(pos, tile)| pos.position_factor() * tile.base_time())
            .sum()
    }

    type Output2 = usize;

    fn part_2(_input: &Self::Input) -> Self::Output2 {
        unimplemented!("part_2")
    }
}

#[cfg(test)]
#[expect(const_item_mutation)]
mod tests {
    use super::*;

    const INPUT: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn test_part1() {
        let parsed = Day09::parser(&mut INPUT).unwrap();
        assert_eq!(Day09::part_1(&parsed), 1853455);
    }
}
