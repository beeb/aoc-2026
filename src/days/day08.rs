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

// get the step number N for a given position (1-indexed) in the sequence
fn get_n(pos: usize, len: usize) -> usize {
    if pos < len {
        return 0;
    }
    let x_i = (pos - len) as f64;
    let n = 0.5 * ((8. * x_i - 7.).sqrt() + 1.);
    n as usize
}

// get the first position in the group for step N (1-indexed)
fn get_x0(n: usize, len: usize) -> usize {
    (n * (n - 1) / 2) + 1 + len
}

// get the character at position `pos`
fn get_target(seed: &[char], pos: usize) -> char {
    let n = get_n(pos, seed.len());
    if n == 0 {
        return seed[pos - 1];
    }
    let x_0 = get_x0(n, seed.len());
    let i = pos - x_0; // pos from the start of group
    let j = n - i - 1; // pos from the start of the parent sequence
    let next_pos = n + j; // the parent sequence starts at N
    if next_pos <= seed.len() {
        return seed[next_pos - 1];
    }
    get_target(seed, next_pos)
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

    type Output2 = String;

    /// Let's consider the sequence of letters after the seed with x being the
    /// position and N the step as described in the problem.
    ///
    /// ```text
    ///                               1  1  1  1  1  1  1  1  1  1  2  2
    /// x: 1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 1
    ///
    /// N: 1, 2, 2, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6
    ///
    /// c: a, c, b, e, d, c, c, a, e, d, e, b, c, a, e, c, d, e, b, c, a
    /// ```
    ///
    /// First, we observe that the mapping from N to x_0 (the first position
    /// in a group for a given step N) is:
    ///
    /// N -> x_0
    /// 1 -> 1
    /// 2 -> 2 = 1 + 1
    /// 3 -> 4 = 1+2 + 1
    /// 4 -> 7 = 1+2+3 + 1
    /// 5 -> 11 = 1+2+3+4 + 1
    /// 6 -> 16 = 1+2+3+4+5 + 1
    ///
    /// So it's the sum of consecutive integers from 1 to (N-1) with 1 added,
    /// since each step is 1 longer than the previous step:
    ///
    /// x_0 = N(N-1)/2 + 1
    ///
    /// We can solve for N (thanks, wolfram alpha), and rounding down allows us
    /// to find the integer step for any `x_i > x_0` in the same group N:
    /// => N(N-1) = 2(x_0 - 1)
    /// => N = floor(0.5 * (sqrt(8 * x_i - 7) + 1))
    ///
    /// Now we can use this to find out the original letter for any position
    /// `pos = len(seed) + x_i` recursively with the steps below.
    ///
    /// Steps:
    /// - calculate x_i from pos (subtracting the length of the seed)
    /// - calculate N from x_i
    /// - calculate x_0 from N (start of the group for step N)
    /// - calculate i = (x_i - x_0), the index (0-based) of the letter in group N
    /// - calculate j = (N - i - 1), the index (0-based) of the letter in the
    ///   parent sequence (the one we copied from in reverse, which starts at
    ///   position N)
    /// - check next_pos = (N + j):
    ///   - if the parent position is in the seed, we have our character
    ///   - if not, we do the same process again with pos = next_pos until we
    ///     fall inside of the seed
    fn part_2(input: &Self::Input) -> Self::Output2 {
        let (seed, start, length) = input;
        let start = start + 100000000000000;
        let mut out = String::new();
        for i in start..(start + *length) {
            out.push(get_target(seed, i));
        }
        out
    }
}

#[cfg(test)]
#[expect(const_item_mutation)]
mod tests {
    use super::*;

    const INPUT: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_part1() {
        let parsed = Day08::parser(&mut INPUT).unwrap();
        assert_eq!(Day08::part_1(&parsed), "dceacbed".to_string());
    }

    #[test]
    fn test_part2() {
        let parsed = Day08::parser(&mut INPUT).unwrap();
        assert_eq!(Day08::part_2(&parsed), "edebcaac".to_string());
    }

    #[test]
    fn test_get_target() {
        assert_eq!(get_target(&['a', 'b', 'c', 'd', 'e'], 4), 'd');
        assert_eq!(get_target(&['a', 'b', 'c', 'd', 'e'], 5), 'e');
        assert_eq!(get_target(&['a', 'b', 'c', 'd', 'e'], 6), 'a');
        assert_eq!(get_target(&['a', 'b', 'c', 'd', 'e'], 7), 'c');
        assert_eq!(get_target(&['a', 'b', 'c', 'd', 'e'], 8), 'b');
    }
}
