use std::{collections::HashMap, range::RangeInclusive};

use winnow::{
    Parser as _, Result,
    ascii::{dec_int, newline},
    combinator::{alt, opt, preceded, separated, separated_pair, seq},
    token::one_of,
};

use crate::days::Day;

const EMPTY_RANGE: RangeInclusive<isize> = RangeInclusive { start: 1, last: 0 };

#[derive(Debug, Clone)]
pub struct Computer {
    acc: isize,
    item_ranges: HashMap<RangeInclusive<isize>, usize>,
}

impl Default for Computer {
    fn default() -> Self {
        Self {
            acc: 2026,
            item_ranges: HashMap::from([((isize::MIN..=isize::MAX).into(), 1)]),
        }
    }
}

impl Computer {
    fn apply(&mut self, instruction: &Instruction) {
        self.acc = instruction.apply(self.acc);
    }

    fn split(&mut self, instruction: &Instruction) {
        let mut new_ranges = HashMap::new();
        for (range, n) in &self.item_ranges {
            let (lo, hi) = (range.start, range.last);
            let (affected_range, unaffected_range) = match instruction.condition() {
                None => (*range, EMPTY_RANGE),
                Some(Condition::Lt(cutoff)) => (
                    RangeInclusive::from(lo..=hi.min(cutoff - 1)),
                    RangeInclusive::from(lo.max(cutoff)..=hi),
                ),
                Some(Condition::Gt(cutoff)) => (
                    RangeInclusive::from(lo.max(cutoff + 1)..=hi),
                    RangeInclusive::from(lo..=hi.min(cutoff)),
                ),
            };
            if !affected_range.is_empty() {
                let a = instruction.apply(affected_range.start);
                let b = instruction.apply(affected_range.last);
                *new_ranges.entry((a.min(b)..=a.max(b)).into()).or_default() += n;
            }
            if !unaffected_range.is_empty() {
                *new_ranges.entry(unaffected_range).or_default() += n;
            }
        }
        self.item_ranges = new_ranges;
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Condition {
    Lt(isize),
    Gt(isize),
}

#[derive(Debug, Clone, Copy)]
pub struct AccPlus {
    value: isize,
    condition: Option<Condition>,
}

impl AccPlus {
    fn apply(self, acc: isize) -> isize {
        match self.condition {
            Some(Condition::Lt(cutoff)) if acc < cutoff => acc.saturating_add(self.value),
            Some(Condition::Gt(cutoff)) if acc > cutoff => acc.saturating_add(self.value),
            None => acc.saturating_add(self.value),
            _ => acc,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MinusAcc {
    value: isize,
    condition: Option<Condition>,
}

impl MinusAcc {
    fn apply(self, acc: isize) -> isize {
        match self.condition {
            Some(Condition::Lt(cutoff)) if acc < cutoff => self.value.saturating_sub(acc),
            Some(Condition::Gt(cutoff)) if acc > cutoff => self.value.saturating_sub(acc),
            None => self.value.saturating_sub(acc),
            _ => acc,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Instruction {
    Plus(AccPlus),
    Minus(MinusAcc),
}

impl Instruction {
    fn condition(&self) -> Option<Condition> {
        match self {
            Instruction::Plus(acc_plus) => acc_plus.condition,
            Instruction::Minus(minus_acc) => minus_acc.condition,
        }
    }

    fn apply(&self, acc: isize) -> isize {
        match self {
            Instruction::Plus(acc_plus) => acc_plus.apply(acc),
            Instruction::Minus(minus_acc) => minus_acc.apply(acc),
        }
    }
}

fn parse_condition(input: &mut &str) -> Result<Condition> {
    let (comp, number) =
        preceded(" if acc ", separated_pair(one_of(('<', '>')), ' ', dec_int)).parse_next(input)?;
    match comp {
        '<' => Ok(Condition::Lt(number)),
        '>' => Ok(Condition::Gt(number)),
        _ => unreachable!(),
    }
}

fn parse_plus_instruction(input: &mut &str) -> Result<AccPlus> {
    seq! {AccPlus {
        _: "acc + ",
        value: dec_int,
        condition: opt(parse_condition)
    }}
    .parse_next(input)
}

fn parse_minus_instruction(input: &mut &str) -> Result<MinusAcc> {
    seq! {MinusAcc {
        value: dec_int,
        _: " - acc",
        condition: opt(parse_condition)
    }}
    .parse_next(input)
}

fn parse_instruction(input: &mut &str) -> Result<Instruction> {
    preceded(
        "acc = ",
        alt((
            parse_plus_instruction.map(Instruction::Plus),
            parse_minus_instruction.map(Instruction::Minus),
        )),
    )
    .parse_next(input)
}

pub struct Day11;

impl Day for Day11 {
    type Input = Vec<Instruction>;

    fn parser(input: &mut &str) -> Result<Self::Input> {
        separated(1.., parse_instruction, newline).parse_next(input)
    }

    type Output1 = isize;

    fn part_1(input: &Self::Input) -> Self::Output1 {
        let mut computer = Computer::default();
        for instruction in input {
            computer.apply(instruction);
        }
        computer.acc
    }

    type Output2 = usize;

    fn part_2(input: &Self::Input) -> Self::Output2 {
        let mut computer = Computer::default();
        for instruction in input {
            computer.split(instruction);
        }
        computer
            .item_ranges
            .iter()
            .filter(|(r, _)| r.contains(&2026))
            .map(|(_, n)| n)
            .sum()
    }
}

#[cfg(test)]
#[expect(const_item_mutation)]
mod tests {
    use super::*;

    const INPUT: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test_part2() {
        let parsed = Day11::parser(&mut INPUT).unwrap();
        assert_eq!(Day11::part_2(&parsed), 40);
    }
}
