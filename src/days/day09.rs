use std::{collections::BTreeMap, fmt};

use derive_more::Display;
use winnow::{
    Parser as _, Result,
    ascii::newline,
    combinator::{repeat, separated},
    token::none_of,
};

use crate::days::Day;

const GRID_SIZE: usize = 140;

#[derive(Debug, Display, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tile {
    #[display("#")]
    Obstruction,
    Trace(TraceTile),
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

impl From<(usize, usize)> for Pos {
    fn from(value: (usize, usize)) -> Self {
        Self {
            x: value.0,
            y: value.1,
        }
    }
}

pub struct Grid(BTreeMap<Pos, Tile>);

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
        dbg!(input);
        unimplemented!("part_1")
    }

    type Output2 = usize;

    fn part_2(_input: &Self::Input) -> Self::Output2 {
        unimplemented!("part_2")
    }
}
