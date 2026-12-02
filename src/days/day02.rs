use itertools::Itertools;
use winnow::{Parser as _, Result, combinator::repeat, token::any};

use crate::days::Day;

#[derive(Debug, Copy, Clone, Default, Hash, PartialEq, Eq)]
pub enum Waypoint {
    #[default]
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    const TOTAL: usize = 6;

    /// The position of the waypoint in the sequence
    fn pos(&self) -> usize {
        match self {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5,
        }
    }

    /// Distance from the current waypoint to the next waypoint of color `next`.
    fn dist(&self, next: &Self) -> usize {
        if next.pos() > self.pos() {
            next.pos() - self.pos()
        } else {
            Waypoint::TOTAL - self.pos() + next.pos()
        }
    }
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => unreachable!("invalid color"),
        }
    }
}

pub struct Day02;

impl Day for Day02 {
    type Input = Vec<Waypoint>;

    fn parser(input: &mut &str) -> Result<Self::Input> {
        repeat(1.., any.map(Waypoint::from)).parse_next(input)
    }

    type Output1 = usize;

    fn part_1(input: &Self::Input) -> Self::Output1 {
        let mut curr = Waypoint::default();
        let mut dist = 0;
        for waypoint in input {
            dist += curr.dist(waypoint);
            curr = *waypoint;
        }
        dist
    }

    type Output2 = usize;

    fn part_2(input: &Self::Input) -> Self::Output2 {
        let mut counts = input.iter().counts();
        let mut curr = Waypoint::default();
        let mut total = 0;
        while let Some((waypoint, count, dist)) = counts
            .iter_mut()
            .filter(|(_, c)| **c > 0)
            .map(|(w, c)| (w, c, curr.dist(w)))
            .max_by_key(|(_, _, dist)| *dist)
        {
            // go to the first waypoint of the new color
            total += dist;
            // run through the rest
            // the distance between two waypoints of the same color is always 6
            total += (*count - 1) * Waypoint::TOTAL;
            *count = 0; // mark color as used up
            curr = **waypoint;
        }
        total
    }
}
