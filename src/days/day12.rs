use std::collections::HashMap;

use pathfinding::{
    directed::dijkstra::{dijkstra, dijkstra_all},
    grid::Grid,
};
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
            Self::Top => (half, 0),
            Self::Right => (ROOM_SIZE - 1, half),
            Self::Bottom => (half, ROOM_SIZE - 1),
            Self::Left => (0, half),
        }
    }

    fn opposite(&self) -> Self {
        match self {
            Self::Top => Self::Bottom,
            Self::Right => Self::Left,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
        }
    }

    fn next(&self, pos: (usize, usize)) -> Option<(usize, usize)> {
        Some(match self {
            Self::Top => (pos.0, pos.1.checked_sub(1)?),
            Self::Right => ((pos.0 < ROOM_SIZE - 1).then_some(pos.0 + 1)?, pos.1),
            Self::Bottom => (pos.0, (pos.1 < ROOM_SIZE - 1).then_some(pos.1 + 1)?),
            Self::Left => (pos.0.checked_sub(1)?, pos.1),
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct Room {
    name: char,
    template: Vec<Vec<char>>,
    layout: Grid,
}

impl Room {
    fn calculate_paths(&self) -> Table {
        let mut out = HashMap::new();
        for a in OPENINGS {
            let res = dijkstra_all(&a.coord(), |p| {
                self.layout.neighbours(*p).into_iter().map(|n| (n, 1))
            });
            for b in OPENINGS {
                if let Some((_, len)) = res.get(&b.coord()) {
                    out.insert((a, b), *len);
                }
            }
        }
        out
    }

    fn successors(
        &self,
        children: &HashMap<char, Table>,
        ((x, y), op): Node,
    ) -> Vec<(Node, usize)> {
        let child = &children[&self.template[y][x]];
        let mut neighbors = Vec::new();
        for b in OPENINGS {
            let Some(len) = child.get(&(op, b)) else {
                continue;
            };
            neighbors.push((((x, y), b), *len));
        }
        if let Some(next) = op.next((x, y)) {
            neighbors.push(((next, op.opposite()), 1));
        }
        neighbors
    }
}

type Node = ((usize, usize), Opening);

type Table = HashMap<(Opening, Opening), usize>;

/// Shortest path from an entry to an exit, at a given expansion level, for a
/// given room.
struct Paths(Vec<HashMap<char, Table>>);

impl Paths {
    fn new(rooms: &HashMap<char, Room>) -> Self {
        let mut out: Vec<HashMap<char, Table>> = vec![
            rooms
                .values()
                .map(|r| (r.name, r.calculate_paths()))
                .collect(),
        ];
        for level in 1..=8 {
            let prev_level = &out[level - 1];
            let mut tables = HashMap::new();
            for room in rooms.values() {
                let mut table = Table::new();
                for a in OPENINGS {
                    let res = dijkstra_all(&(a.coord(), a), |&p| room.successors(prev_level, p));
                    for b in OPENINGS {
                        if let Some((_, len)) = res.get(&(b.coord(), b)) {
                            table.insert((a, b), *len);
                        }
                    }
                }
                tables.insert(room.name, table);
            }
            out.push(tables);
        }
        Self(out)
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
        let paths = Paths::new(input);
        let mut all = Vec::new();
        for start_y in 0..ROOM_SIZE {
            let Some(res) = dijkstra(
                &((0, start_y), Opening::Left),
                |&p| input[&'T'].successors(&paths.0[8], p),
                |&((x, _), op)| x == ROOM_SIZE - 1 && op == Opening::Right,
            ) else {
                continue;
            };
            all.push(res.1);
        }
        all.into_iter().min().unwrap()
    }

    type Output2 = usize;

    fn part_2(_input: &Self::Input) -> Self::Output2 {
        0
    }
}
