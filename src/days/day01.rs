use std::cmp::Reverse;

use itertools::Itertools;
use winnow::{
    Parser as _, Result,
    ascii::{dec_uint, line_ending},
    combinator::separated,
};

use crate::days::Day;

pub struct Day01;

impl Day for Day01 {
    type Input = Vec<usize>;

    fn parser(input: &mut &str) -> Result<Self::Input> {
        separated(1.., dec_uint::<_, usize, _>, line_ending).parse_next(input)
    }

    type Output1 = usize;

    fn part_1(input: &Self::Input) -> Self::Output1 {
        let counts = input.iter().counts();
        counts
            .into_iter()
            .sorted_unstable_by_key(|(_, v)| Reverse(*v))
            .take(3)
            .map(|(k, _)| *k)
            .product()
    }

    type Output2 = usize;

    fn part_2(input: &Self::Input) -> Self::Output2 {
        let counts = input.iter().counts();
        counts
            .into_iter()
            .sorted_unstable_by_key(|(_, v)| *v)
            .take(3)
            .map(|(k, _)| *k)
            .product()
    }
}
