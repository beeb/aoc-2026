use itertools::Itertools as _;
use winnow::{
    Parser as _, Result,
    ascii::{dec_uint, line_ending},
    combinator::{preceded, repeat},
    token::none_of,
};

use crate::days::Day;

fn parse_seed(input: &mut &str) -> Result<Vec<char>> {
    preceded("Seed: ", repeat(1.., none_of(['\n']))).parse_next(input)
}

fn parse_start(input: &mut &str) -> Result<usize> {
    preceded("Password start: ", dec_uint).parse_next(input)
}

fn parse_length(input: &mut &str) -> Result<usize> {
    preceded("Password length: ", dec_uint).parse_next(input)
}

pub struct Day08;

impl Day for Day08 {
    type Input = (Vec<char>, usize, usize);

    fn parser(input: &mut &str) -> Result<Self::Input> {
        let (seed, _, start, _, length) = (
            parse_seed,
            line_ending,
            parse_start,
            line_ending,
            parse_length,
        )
            .parse_next(input)?;
        Ok((seed, start, length))
    }

    type Output1 = String;

    fn part_1(input: &Self::Input) -> Self::Output1 {
        let (seed, start, length) = input;
        let start = start - 1;
        let mut str = seed.iter().join("");
        for step in 1.. {
            let offset = step - 1;
            let add: String = str[offset..(2 * step - 1)].chars().rev().collect();
            str.push_str(&add);
            if str.len() > start + length {
                break;
            }
        }
        str[start..(start + *length)].to_string()
    }

    type Output2 = usize;

    fn part_2(_input: &Self::Input) -> Self::Output2 {
        //x 1, 2, 3, 4, 5, 6, 7, 8, 9,10,11,12,13,14,15,16, 17, 18,19,20,21, 22, 23, 24, 25,26,27,28
        //N 1, 2, 2, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 5, 6,  6,  6, 6, 6, 6,  7,  7,  7,  7, 7, 7, 7
        //  a, c, b, e, d, c, c, a, e, d, e, b, c, a, e, c,  d,  e, b, c, a,  a,  c,  c,  d, e, b, c
        //  1, 3, 2, 5, 4, 3, 7, 6, 5, 4, 9, 8, 7, 6, 5, 11, 10, 9, 8, 7, 6, 13, 12, 11, 10, 9, 8, 7
        //  1, 3, 2, 5, 4, 3, 3, 1, 5, 4, 5, 2, 3, 1, 5, 3,  4,  5, 2, 3, 1,  1,  3,  3,  4, 5, 2, 3
        //  0, 0, 0, 0, 0, 0, 4, 5, 0, 0, 4, 6, 4, 5, 0, 8,  6,  4, 6, 4, 5, 12,  9,  8,  6
        // x0 = N(N-1)/2 + 1
        // N -> x_0
        // 1 -> 1 =
        // 2 -> 2 =
        // 3 -> 4 = 1+2 + 1
        // 4 -> 7 = 1+2+3 + 1
        // 5 -> 11 = 1+2+3+4 + 1
        // 6 -> 16 = 6*5/2 + 1 = 30/2 + 1 = 16
        // 7 -> 22
        //
        // => N(N-1) = 2(x_0 - 1)
        // => N = floor(0.5 * (sqrt(8 * x_i - 7) + 1))
        0
    }
}
