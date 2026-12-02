use winnow::{Parser as _, Result, combinator::repeat, token::any};

use crate::days::Day;

#[derive(Debug, Default)]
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
        let chars: Vec<char> = repeat(1.., any).parse_next(input)?;
        Ok(chars.into_iter().map(Waypoint::from).collect())
    }

    type Output1 = usize;

    fn part_1(input: &Self::Input) -> Self::Output1 {
        let mut pos = 0;
        let mut dist = 0;
        for waypoint in input {
            let add = if waypoint.pos() > pos {
                waypoint.pos() - pos
            } else {
                Waypoint::TOTAL - pos + waypoint.pos()
            };
            dist += add;
            pos = waypoint.pos();
        }
        dist
    }

    type Output2 = usize;

    fn part_2(_input: &Self::Input) -> Self::Output2 {
        unimplemented!("part_2")
    }
}
