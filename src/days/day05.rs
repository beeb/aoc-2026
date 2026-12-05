use std::collections::{BTreeSet, VecDeque};

use itertools::{Itertools, repeat_n};
use winnow::{
    Parser as _, Result,
    ascii::dec_uint,
    combinator::{alt, delimited, separated},
    token::one_of,
};

use crate::days::Day;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Append(AppendButton),
    Op(OperationButton),
    Repl(ReplaceButton),
    Oct(OctalButton),
    Bksp(BackspaceButton),
}

impl Button {
    fn apply(&self, screen: usize) -> usize {
        let new = match self {
            Button::Append(b) => b.apply(screen),
            Button::Op(b) => b.apply(screen),
            Button::Repl(b) => b.apply(screen),
            Button::Oct(_) => OctalButton::apply(screen),
            Button::Bksp(_) => BackspaceButton::apply(screen),
        };
        if new > 9999 { screen } else { new }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppendButton(usize);

impl AppendButton {
    fn apply(&self, screen: usize) -> usize {
        screen * 10 + self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    Mul,
    Div,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperationButton {
    op: Operator,
    value: usize,
}

impl OperationButton {
    fn apply(&self, screen: usize) -> usize {
        match self.op {
            Operator::Mul => screen * self.value,
            Operator::Div => screen / self.value,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplaceButton {
    from: usize,
    to: usize,
}

impl ReplaceButton {
    fn apply(&self, screen: usize) -> usize {
        screen
            .to_string()
            .replace(&self.from.to_string(), &self.to.to_string())
            .parse()
            .unwrap()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OctalButton;

impl OctalButton {
    fn apply(screen: usize) -> usize {
        format!("{screen:o}").parse().unwrap()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackspaceButton;

impl BackspaceButton {
    fn apply(screen: usize) -> usize {
        screen / 10
    }
}

fn parse_append_button(input: &mut &str) -> Result<AppendButton> {
    let value = delimited('[', dec_uint, ']').parse_next(input)?;
    Ok(AppendButton(value))
}

fn parse_operator(input: &mut &str) -> Result<Operator> {
    let char = one_of(('*', '/')).parse_next(input)?;
    Ok(match char {
        '*' => Operator::Mul,
        '/' => Operator::Div,
        _ => unreachable!("invalid operator"),
    })
}

fn parse_op_button(input: &mut &str) -> Result<OperationButton> {
    let (op, value) = delimited('[', (parse_operator, dec_uint), ']').parse_next(input)?;
    Ok(OperationButton { op, value })
}

fn parse_replace_button(input: &mut &str) -> Result<ReplaceButton> {
    let (from, _, to) = delimited('[', (dec_uint, "->", dec_uint), ']').parse_next(input)?;
    Ok(ReplaceButton { from, to })
}

fn parse_octal_button(input: &mut &str) -> Result<OctalButton> {
    "[oct]".map(|_| OctalButton).parse_next(input)
}

fn parse_backspace_button(input: &mut &str) -> Result<BackspaceButton> {
    "[bksp]".map(|_| BackspaceButton).parse_next(input)
}

fn parse_button(input: &mut &str) -> Result<Button> {
    alt((
        parse_octal_button.map(Button::Oct),
        parse_backspace_button.map(Button::Bksp),
        parse_op_button.map(Button::Op),
        parse_replace_button.map(Button::Repl),
        parse_append_button.map(Button::Append),
    ))
    .parse_next(input)
}

fn parse_buttons(input: &mut &str) -> Result<Vec<Button>> {
    separated(1.., parse_button, ' ').parse_next(input)
}

pub struct Day05;

impl Day for Day05 {
    type Input = Vec<Button>;

    fn parser(input: &mut &str) -> Result<Self::Input> {
        parse_buttons(input)
    }

    type Output1 = usize;

    fn part_1(input: &Self::Input) -> Self::Output1 {
        let mut res = BTreeSet::new();
        for buttons in repeat_n(input.iter(), 3).multi_cartesian_product() {
            let mut screen = 0;
            for button in buttons {
                screen = button.apply(screen);
            }
            res.insert(screen);
        }
        res.into_iter().sum()
    }

    type Output2 = usize;

    fn part_2(input: &Self::Input) -> Self::Output2 {
        // simple BFS
        let mut seen = BTreeSet::from_iter([0]);
        let mut candidates: VecDeque<_> = input.iter().copied().map(|b| (b, 0)).collect();
        while let Some((button, screen)) = candidates.pop_front() {
            let new = button.apply(screen);
            if !seen.contains(&new) {
                seen.insert(new);
                for next in input.iter().copied() {
                    // if the button didn't have an effect, no need to try it again
                    if new == screen && next == button {
                        continue;
                    }
                    candidates.push_back((next, new));
                }
            }
        }
        seen.into_iter().sum()
    }
}

#[cfg(test)]
#[expect(const_item_mutation)]
mod tests {
    use super::*;

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part2() {
        let parsed = Day05::parser(&mut INPUT).unwrap();
        assert_eq!(Day05::part_2(&parsed), 35332647);
    }
}
