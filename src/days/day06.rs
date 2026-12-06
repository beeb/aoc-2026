use std::collections::{BTreeMap, BTreeSet, VecDeque};

use itertools::Itertools;
use petgraph::{
    algo::astar,
    graph::{NodeIndex, UnGraph},
};
use winnow::{
    Parser as _, Result,
    ascii::{dec_uint, newline},
    combinator::{separated, separated_pair},
};

use crate::days::Day;

const GRID_SIZE: i32 = 41;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Pos {
    x: i32,
    y: i32,
}

impl Pos {
    fn next(self, dir: Dir) -> Pos {
        match dir {
            Dir::Right => Pos {
                x: self.x + 1,
                y: self.y,
            },
            Dir::Down => Pos {
                x: self.x,
                y: self.y + 1,
            },
            Dir::Left => Pos {
                x: self.x - 1,
                y: self.y,
            },
            Dir::Up => Pos {
                x: self.x,
                y: self.y - 1,
            },
        }
    }

    fn rotate(self) -> Self {
        let translate = GRID_SIZE / 2;
        let x = self.x - translate;
        let y = self.y - translate;
        let (x, y) = (y, -x);
        Pos {
            x: x + translate,
            y: y + translate,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Dir {
    Right,
    Down,
    Left,
    Up,
}

impl Dir {
    fn next(self) -> Self {
        match self {
            Dir::Right => Dir::Down,
            Dir::Down => Dir::Left,
            Dir::Left => Dir::Up,
            Dir::Up => Dir::Right,
        }
    }

    fn prev(self) -> Self {
        match self {
            Dir::Right => Dir::Up,
            Dir::Down => Dir::Right,
            Dir::Left => Dir::Down,
            Dir::Up => Dir::Left,
        }
    }
}

struct Grid {
    coords_by_id: BTreeMap<usize, Pos>,
}

impl Grid {
    fn new(graph: &UnGraph<usize, ()>) -> Self {
        let mut dir = Dir::Right;
        let mut pos = Pos { x: 0, y: 0 };
        // pick one corner as the starting point
        let mut node = graph
            .node_indices()
            .find(|n| graph.neighbors(*n).count() == 2)
            .unwrap();
        let mut coords = BTreeMap::new();
        let mut coords_by_id = BTreeMap::new();
        let mut seen = BTreeMap::new();
        coords.insert(node, pos);
        coords_by_id.insert(*graph.node_weight(node).unwrap(), pos);
        seen.insert(pos, node);
        // go around the grid in a spiral, from the top-left up to the center
        // 1--2--3
        //       |
        // 8->9  4
        // |     |
        // 7--6--5
        loop {
            // next coordinate in the direction we're currently walking
            let mut next_pos = pos.next(dir);
            if next_pos.x > GRID_SIZE - 1
                || next_pos.y > GRID_SIZE - 1
                || next_pos.x < 0
                || next_pos.y < 0
                || seen.contains_key(&next_pos)
            {
                // that position is invalid because either:
                // - outside the grid
                // - already visited
                // we must turn right and continue
                dir = dir.next();
                next_pos = pos.next(dir);
            }
            // find the node corresponding to the next position
            let mut neighbors = graph
                .neighbors(node)
                .filter(|n| !coords.contains_key(n))
                // prioritize low cardinality neighbors (edges and corners)
                .map(|n| (n, graph.edges(n).count()))
                .sorted_by_key(|(_, card)| *card);
            let Some((mut next_node, cardinality)) = neighbors.next() else {
                // the node has no neighbors, we're done
                break;
            };
            if cardinality == 4 {
                // we can have 2 candidates here, we need to check which one
                // is the right one (i.e. the one that has the expected other
                // neighbor we already saw on that side of the grid).
                // In the example below, if we're visiting 8, we have 9 and 13
                // as unseen candidates. We know the desired one must have 4
                // as a neighbor to continue in the same direction.
                //
                // 1--2--3--4--5
                //             |
                // 6--7->8  9  10
                // |           |
                // 11 12 13 14 15
                // |           |
                // 17 18 19 20 21
                // |           |
                // 22-23-24-25-26
                let outer_pos = next_pos.next(dir.prev()); // target seen node position
                let outer_node = seen.get(&outer_pos).unwrap(); // target seen node
                if !graph.contains_edge(next_node, *outer_node) {
                    // the first candidate was the wrong one, let's pick the next
                    next_node = neighbors.next().unwrap().0;
                }
            }
            // let's record that we found the next node
            pos = next_pos;
            node = next_node;
            coords.insert(node, pos);
            coords_by_id.insert(*graph.node_weight(node).unwrap(), pos);
            seen.insert(pos, node);
        }
        Self { coords_by_id }
    }
}

fn parse_line(input: &mut &str) -> Result<(usize, Vec<usize>)> {
    separated_pair(dec_uint, '-', separated(1.., dec_uint::<_, usize, _>, ',')).parse_next(input)
}

pub struct Day06;

impl Day for Day06 {
    type Input = UnGraph<usize, ()>;

    fn parser(input: &mut &str) -> Result<Self::Input> {
        let mut mapping = BTreeMap::new();
        let mut graph = UnGraph::new_undirected();
        let lines: Vec<_> = separated(1.., parse_line, newline).parse_next(input)?;
        for (orig, right) in lines {
            let orig_node = *mapping.entry(orig).or_insert_with(|| graph.add_node(orig));
            mapping.insert(orig, orig_node);
            for dest in right {
                let dest_node = *mapping.entry(dest).or_insert_with(|| graph.add_node(dest));
                graph.add_edge(orig_node, dest_node, ());
            }
        }
        Ok(graph)
    }

    type Output1 = usize;

    fn part_1(graph: &Self::Input) -> Self::Output1 {
        let grid = Grid::new(graph);
        grid.coords_by_id
            .into_iter()
            .find(|(_, pos)| pos == &Pos { x: 20, y: 20 })
            .unwrap()
            .0
    }

    type Output2 = String;

    fn part_2(graph: &Self::Input) -> Self::Output2 {
        let grid = Grid::new(graph);
        // graphical analysis shows I need to rotate by 90 degrees once and then
        // translate to match the reference points
        let point1 = grid.coords_by_id.get(&1).unwrap().rotate();
        let dx1 = 47 - point1.x;
        let dy1 = 30 - point1.y;
        let coords = grid.coords_by_id.get(&2026).unwrap().rotate();
        format!("{},{}", coords.x + dx1, coords.y + dy1)
    }
}
