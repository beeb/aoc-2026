use std::fmt;

use anyhow::bail;
use itertools::{Itertools, repeat_n};
use winnow::{
    Parser as _, Result,
    ascii::newline,
    combinator::{repeat, separated},
    token::one_of,
};

use crate::days::Day;

#[derive(Copy, Clone, Default, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum Color {
    #[default]
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl fmt::Debug for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Red => write!(f, "r"),
            Self::Orange => write!(f, "o"),
            Self::Yellow => write!(f, "y"),
            Self::Green => write!(f, "g"),
            Self::Blue => write!(f, "b"),
            Self::Violet => write!(f, "v"),
        }
    }
}

impl Color {
    const ALL: [Self; 6] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
    ];
}

impl TryFrom<char> for Color {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => bail!("can't read color"),
        })
    }
}

#[derive(Clone)]
pub struct BarCode(Vec<Option<Color>>);

impl fmt::Debug for BarCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for c in &self.0 {
            match c {
                Some(color) => write!(f, "{color:?}")?,
                None => write!(f, "?")?,
            }
        }
        Ok(())
    }
}

impl BarCode {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn start(&self, len: usize) -> &[Option<Color>] {
        &self.0[..len]
    }

    fn start_mut(&mut self, len: usize) -> &mut [Option<Color>] {
        &mut self.0[..len]
    }

    fn rest(&self, len: usize) -> &[Option<Color>] {
        &self.0[len..]
    }

    fn unknowns(&self, len: usize) -> usize {
        self.start(len).iter().filter(|x| x.is_none()).count()
    }

    fn instructions(&self) -> usize {
        for len in 1..self.len() {
            let unknowns = self.unknowns(len);
            if unknowns == 0 && self.is_valid(len) {
                return len;
            } else if unknowns == 0 {
                continue;
            }
            for comb in repeat_n(Color::ALL.iter().copied(), unknowns).multi_cartesian_product() {
                let mut candidate = self.clone();
                candidate.fill_to_length(len, &comb);
                if candidate.is_valid(len) {
                    return len;
                }
            }
        }
        self.len()
    }

    fn fill_to_length(&mut self, len: usize, comb: &[Color]) {
        let mut i = 0;
        for pos in self.start_mut(len) {
            if pos.is_none() {
                *pos = Some(comb[i]);
                i += 1;
            }
        }
    }

    fn is_valid(&self, len: usize) -> bool {
        for (start, rest) in self.start(len).iter().cycle().zip(self.rest(len).iter()) {
            if rest.is_none() {
                continue;
            }
            if start == rest {
                continue;
            }
            return false;
        }
        true
    }

    fn append(&mut self, other: &mut Self) {
        self.0.append(&mut other.0);
    }
}

fn parse_barcode(input: &mut &str) -> Result<BarCode> {
    let chars: Vec<_> =
        repeat(1.., one_of(('r', 'o', 'y', 'g', 'b', 'v', '?'))).parse_next(input)?;
    Ok(BarCode(
        chars.into_iter().map(|c| Color::try_from(c).ok()).collect(),
    ))
}

pub struct Day04;

impl Day for Day04 {
    type Input = Vec<BarCode>;

    fn parser(input: &mut &str) -> Result<Self::Input> {
        separated(1.., parse_barcode, newline).parse_next(input)
    }

    type Output1 = usize;

    fn part_1(input: &Self::Input) -> Self::Output1 {
        input.iter().map(BarCode::instructions).sum()
    }

    type Output2 = usize;

    fn part_2(input: &Self::Input) -> Self::Output2 {
        let mut barcode = input.first().unwrap().clone();
        for mut other in input.iter().skip(1).cloned() {
            barcode.append(&mut other);
        }
        // dbg!(&barcode);
        // barcode.instructions()
        0
    }
}

#[cfg(test)]
#[expect(const_item_mutation)]
mod tests {
    use super::*;

    const INPUT: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn test_part1() {
        let parsed = Day04::parser(&mut INPUT).unwrap();
        assert_eq!(Day04::part_1(&parsed), 16);
    }

    // #[test]
    // fn test_part2() {
    //     let parsed = Day04::parser(&mut INPUT).unwrap();
    //     assert_eq!(Day04::part_2(&parsed), 33);
    // }
}
