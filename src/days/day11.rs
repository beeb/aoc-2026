use winnow::{
    Parser as _, Result,
    ascii::{dec_int, newline},
    combinator::{alt, opt, preceded, separated, separated_pair, seq},
    token::one_of,
};

use crate::days::Day;

#[derive(Debug, Clone, Copy)]
pub struct Computer {
    acc: isize,
}

impl Default for Computer {
    fn default() -> Self {
        Self { acc: 2026 }
    }
}

impl Computer {
    fn apply(&mut self, instruction: &Instruction) {
        self.acc = match instruction {
            Instruction::Plus(acc_plus) => acc_plus.apply(self.acc),
            Instruction::Minus(minus_acc) => minus_acc.apply(self.acc),
        };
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
            Some(Condition::Lt(cutoff)) if acc < cutoff => acc + self.value,
            Some(Condition::Gt(cutoff)) if acc > cutoff => acc + self.value,
            None => acc + self.value,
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
            Some(Condition::Lt(cutoff)) if acc < cutoff => self.value - acc,
            Some(Condition::Gt(cutoff)) if acc > cutoff => self.value - acc,
            None => self.value - acc,
            _ => acc,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Instruction {
    Plus(AccPlus),
    Minus(MinusAcc),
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

    fn part_2(_input: &Self::Input) -> Self::Output2 {
        unimplemented!("part_2")
    }
}
