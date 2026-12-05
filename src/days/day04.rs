use std::fmt;

use anyhow::bail;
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

    fn rest(&self, len: usize) -> &[Option<Color>] {
        &self.0[len..]
    }

    fn is_valid(&self, len: usize) -> bool {
        let rest = self.rest(len);
        for (i, c) in self.start(len).iter().enumerate() {
            let others = rest
                .iter()
                .enumerate()
                .filter(|(j, _)| j % len == i)
                .map(|(_, c)| c);
            if !is_compatible(c, others) {
                return false;
            }
        }
        true
    }

    fn instructions(&self) -> usize {
        let mut res = 0;
        for len in (1..=self.len()).rev() {
            if self.is_valid(len) {
                res = len;
            }
        }
        res
    }

    fn append(&mut self, other: &mut Self) {
        self.0.append(&mut other.0);
    }
}

fn is_compatible<'a>(
    color: &'a Option<Color>,
    mut others: impl Iterator<Item = &'a Option<Color>>,
) -> bool {
    match color {
        Some(c) => others.all(|other| match (c, other) {
            (_, None) => true,
            (c1, Some(c2)) => c1 == c2,
        }),
        None => {
            let Some(first) = others.next() else {
                return true;
            };
            is_compatible(first, others)
        }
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
        barcode.instructions()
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

    const INPUT2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn test_part1() {
        let parsed = Day04::parser(&mut INPUT).unwrap();
        assert_eq!(Day04::part_1(&parsed), 16);
    }

    #[test]
    fn test_part2() {
        let parsed = Day04::parser(&mut INPUT2).unwrap();
        assert_eq!(Day04::part_2(&parsed), 16);
    }

    #[test]
    fn test_is_compatible() {
        assert!(is_compatible(
            &Some(Color::Red),
            [Some(Color::Red), Some(Color::Red)].iter()
        ));
        assert!(is_compatible(
            &Some(Color::Red),
            [Some(Color::Red), None].iter()
        ));
        assert!(is_compatible(
            &Some(Color::Red),
            [None, Some(Color::Red), None].iter()
        ));
        assert!(is_compatible(&None, [Some(Color::Blue)].iter()));
        assert!(is_compatible(&None, [Some(Color::Blue), None].iter()));
        assert!(is_compatible(
            &None,
            [Some(Color::Blue), None, Some(Color::Blue)].iter()
        ));
        assert!(!is_compatible(
            &Some(Color::Red),
            [None, Some(Color::Red), None, Some(Color::Blue)].iter()
        ));
        assert!(!is_compatible(
            &Some(Color::Red),
            [Some(Color::Blue)].iter()
        ));
        assert!(!is_compatible(
            &None,
            [Some(Color::Blue), None, Some(Color::Red)].iter()
        ));
    }

    #[test]
    fn test_is_valid2() {
        let parsed = Day04::parser(&mut INPUT).unwrap();
        for barcode in parsed {
            assert!(barcode.is_valid(barcode.len()));
            assert!(barcode.is_valid(barcode.instructions()));
        }
    }
}
