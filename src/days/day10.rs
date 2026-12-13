use itertools::Itertools;
use pathfinding::{
    directed::{astar::astar, dijkstra::dijkstra_all},
    grid::Grid,
};
use winnow::{
    Parser as _, Result,
    ascii::newline,
    combinator::{repeat, separated},
    token::one_of,
};

use crate::days::Day;

const DIRS: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct Robot {
    x: usize,
    y: usize,
}

impl Robot {
    fn pos(&self) -> (usize, usize) {
        (self.x, self.y)
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct Shelter {
    x: usize,
    y: usize,
}

impl Shelter {
    fn pos(&self) -> (usize, usize) {
        (self.x, self.y)
    }
}

#[derive(Debug, Clone)]
pub struct Region {
    grid: Grid,
    robots: Vec<Robot>,
    shelters: Vec<Shelter>,
}

impl Region {
    fn find_paths(&self) -> usize {
        let mut res = 0;
        for (robot, shelter) in self.robots.iter().zip(self.shelters.iter()) {
            let (_, len) = astar(
                &robot.pos(),
                |p| self.grid.neighbours(*p).into_iter().map(|n| (n, 1)),
                |p| self.grid.distance(*p, shelter.pos()),
                |p| p == &shelter.pos(),
            )
            .unwrap();
            res += len;
        }
        res
    }

    fn find_paths_broadcast(&self) -> usize {
        // use real path distance to each shelter for the lower bounds in A*
        let dists = self
            .shelters
            .iter()
            .map(|s| {
                dijkstra_all(&s.pos(), |p| {
                    self.grid.neighbours(*p).into_iter().map(|n| (n, 1))
                })
            })
            .collect_vec();
        let (_, len) = astar(
            &self.robots.iter().map(|r| r.pos()).collect_vec(),
            |pos| {
                DIRS.map(|(dx, dy)| {
                    let next = pos
                        .iter()
                        .map(|&(x, y)| {
                            let n = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
                            if self.grid.has_vertex(n) { n } else { (x, y) }
                        })
                        .collect_vec();

                    (next, 1)
                })
            },
            |pos| {
                pos.iter()
                    .enumerate()
                    .map(|(i, p)| dists[i].get(p).map_or(0, |&(_, d)| d))
                    .max()
                    .unwrap()
            },
            |pos| {
                pos.iter()
                    .enumerate()
                    .all(|(i, p)| p == &self.shelters[i].pos())
            },
        )
        .unwrap();
        len
    }
}

fn parse_line(input: &mut &str) -> Result<Vec<char>> {
    repeat(1.., one_of(['#', '@', '.', 'S'])).parse_next(input)
}

fn parse_region(input: &mut &str) -> Result<Region> {
    let lines: Vec<_> = separated(1.., parse_line, newline).parse_next(input)?;
    let mut grid = Grid::new(lines[0].len(), lines.len());
    let mut robots = Vec::new();
    let mut shelters = Vec::new();
    for (y, line) in lines.into_iter().enumerate() {
        for (x, tile) in line.into_iter().enumerate() {
            match tile {
                '#' => {
                    grid.add_vertex((x, y));
                }
                '@' => {
                    robots.push(Robot { x, y });
                }
                'S' => {
                    shelters.push(Shelter { x, y });
                }
                _ => {}
            }
        }
    }
    grid.invert();
    Ok(Region {
        grid,
        robots,
        shelters,
    })
}

pub struct Day10;

impl Day for Day10 {
    type Input = Vec<Region>;

    fn parser(input: &mut &str) -> Result<Self::Input> {
        separated(1.., parse_region, (newline, newline)).parse_next(input)
    }

    type Output1 = usize;

    fn part_1(input: &Self::Input) -> Self::Output1 {
        input.iter().map(|region| region.find_paths()).product()
    }

    type Output2 = usize;

    fn part_2(input: &Self::Input) -> Self::Output2 {
        input
            .iter()
            .map(|region| region.find_paths_broadcast())
            .product()
    }
}

#[cfg(test)]
#[expect(const_item_mutation)]
mod tests {
    use super::*;

    const INPUT: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

    #[test]
    fn test_part2() {
        let parsed = Day10::parser(&mut INPUT).unwrap();
        assert_eq!(Day10::part_2(&parsed), 21);
    }
}
