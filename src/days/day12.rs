use std::collections::HashMap;

use itertools::Itertools;
use pathfinding::{directed::astar::astar, grid::Grid};
use winnow::{
    Parser as _, Result,
    ascii::newline,
    combinator::{delimited, repeat, separated, seq},
    token::{any, none_of},
};

use crate::days::Day;

const ROOM_SIZE: usize = 19;

const OPENINGS: [Opening; 4] = [Opening::Top, Opening::Right, Opening::Bottom, Opening::Left];

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Opening {
    Top,
    Right,
    Bottom,
    Left,
}

impl Opening {
    fn coord(&self) -> (usize, usize) {
        let half = ROOM_SIZE / 2;
        match self {
            Opening::Top => (half, 0),
            Opening::Right => (ROOM_SIZE - 1, half),
            Opening::Bottom => (half, ROOM_SIZE - 1),
            Opening::Left => (0, half),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Room {
    name: char,
    template: Vec<Vec<char>>,
    layout: Grid,
    /// Shortest path from and entry to an exit
    shortest_paths: HashMap<(Opening, Opening), usize>,
}

impl Room {
    fn calculate_paths(&mut self) {
        for [a, b] in OPENINGS.into_iter().array_combinations() {
            let Some(len) = astar(
                &a.coord(),
                |p| self.layout.neighbours(*p).into_iter().map(|n| (n, 1)),
                |p| self.layout.distance(*p, b.coord()),
                |p| p == &b.coord(),
            )
            .map(|(_, len)| len) else {
                continue;
            };
            self.shortest_paths.insert((a, b), len);
            self.shortest_paths.insert((b, a), len);
        }
    }
}

fn parse_room_name(input: &mut &str) -> Result<char> {
    delimited("Room \"", any, "\":").parse_next(input)
}

fn parse_line(input: &mut &str) -> Result<Vec<char>> {
    repeat(1.., none_of(['\n'])).parse_next(input)
}

fn parse_template(input: &mut &str) -> Result<Vec<Vec<char>>> {
    separated(1.., parse_line, newline).parse_next(input)
}

fn parse_layout(input: &mut &str) -> Result<Grid> {
    let grid: Vec<_> = separated(1.., parse_line, newline).parse_next(input)?;
    let mut layout = Grid::new(ROOM_SIZE, ROOM_SIZE);
    for (y, row) in grid.into_iter().enumerate() {
        for (x, tile) in row.into_iter().enumerate() {
            if tile == '.' {
                layout.add_vertex((x, y));
            }
        }
    }
    Ok(layout)
}

fn parse_room(input: &mut &str) -> Result<Room> {
    seq! {Room{
        name: parse_room_name,
        _: (newline, newline),
        template: parse_template,
        _: (newline, newline),
        layout: parse_layout,
        ..Default::default()
    }}
    .parse_next(input)
}

pub struct Day12;

impl Day for Day12 {
    type Input = HashMap<char, Room>;

    fn parser(input: &mut &str) -> Result<Self::Input> {
        let rooms: Vec<_> =
            separated(1.., parse_room, (newline, newline, newline)).parse_next(input)?;
        Ok(rooms.into_iter().map(|r| (r.name, r)).collect())
    }

    type Output1 = usize;

    fn part_1(input: &Self::Input) -> Self::Output1 {
        let mut rooms = input.clone();
        for room in rooms.values_mut() {
            room.calculate_paths();
        }
        unimplemented!("part_1")
    }

    type Output2 = usize;

    fn part_2(_input: &Self::Input) -> Self::Output2 {
        unimplemented!("part_2")
    }
}
