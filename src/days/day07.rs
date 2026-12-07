use std::{
    collections::{BTreeMap, HashMap},
    fmt,
};

use good_lp::{
    ProblemVariables, Solution, SolverModel, Variable, constraint, default_solver, variable,
    variables,
};
use winnow::{
    Parser as _, Result,
    ascii::{alpha1, dec_int, line_ending},
    combinator::{alt, separated, separated_pair},
};

use crate::days::Day;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Instruction {
    At(At),
    Offset(Offset),
    Between(Between),
}

impl Instruction {
    fn loc(&self) -> &str {
        match self {
            Instruction::At(at) => &at.loc,
            Instruction::Offset(offset) => &offset.loc,
            Instruction::Between(between) => &between.loc,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct At {
    loc: String,
    pos: Pos,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Offset {
    loc: String,
    dx: isize,
    dy: isize,
    from: String,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Between {
    loc: String,
    a: String,
    b: String,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pos {
    x: isize,
    y: isize,
}

impl fmt::Display for Pos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

fn parse_at(input: &mut &str) -> Result<At> {
    let (loc, (x, y)) = separated_pair(alpha1, " is at ", separated_pair(dec_int, ',', dec_int))
        .parse_next(input)?;
    let pos = Pos { x, y };
    Ok(At {
        loc: loc.to_string(),
        pos,
    })
}

fn parse_offset(input: &mut &str) -> Result<Offset> {
    let (loc, ((dx, dy), from)) = separated_pair(
        alpha1,
        " is ",
        separated_pair(
            separated_pair(
                alt((dec_int, "-0".map(|_| 0), "+0".map(|_| 0))),
                ',',
                alt((dec_int, "-0".map(|_| 0), "+0".map(|_| 0))),
            ),
            " from ",
            alpha1,
        ),
    )
    .parse_next(input)?;
    Ok(Offset {
        loc: loc.to_string(),
        dx,
        dy,
        from: from.to_string(),
    })
}

fn parse_between(input: &mut &str) -> Result<Between> {
    let (loc, (a, b)) = separated_pair(
        alpha1,
        " is between ",
        separated_pair(alpha1, " and ", alpha1),
    )
    .parse_next(input)?;
    Ok(Between {
        loc: loc.to_string(),
        a: a.to_string(),
        b: b.to_string(),
    })
}

fn parse_instruction(input: &mut &str) -> Result<Instruction> {
    alt((
        parse_at.map(Instruction::At),
        parse_offset.map(Instruction::Offset),
        parse_between.map(Instruction::Between),
    ))
    .parse_next(input)
}

/// Add two variables for location.x and location.y
fn add_vars(
    variables: &mut HashMap<String, (Variable, Variable)>,
    problem: &mut ProblemVariables,
    name: &str,
) -> (Variable, Variable) {
    *variables
        .entry(name.to_string())
        .or_insert_with(|| (problem.add(variable()), problem.add(variable())))
}

pub struct Day07;

impl Day for Day07 {
    type Input = Vec<Instruction>;

    fn parser(input: &mut &str) -> Result<Self::Input> {
        separated(1.., parse_instruction, line_ending).parse_next(input)
    }

    type Output1 = String;

    fn part_1(input: &Self::Input) -> Self::Output1 {
        let mut locations = BTreeMap::new();
        while !locations.contains_key("SHOVEL") {
            for instr in input {
                if locations.contains_key(instr.loc()) {
                    continue;
                }
                match instr {
                    Instruction::At(at) => {
                        locations.insert(at.loc.clone(), at.pos);
                    }
                    Instruction::Offset(offset) if let Some(from) = locations.get(&offset.from) => {
                        let pos = Pos {
                            x: from.x + offset.dx,
                            y: from.y + offset.dy,
                        };
                        locations.insert(offset.loc.clone(), pos);
                    }
                    Instruction::Between(between)
                        if let (Some(a), Some(b)) =
                            (locations.get(&between.a), locations.get(&between.b)) =>
                    {
                        let pos = Pos {
                            x: (a.x + b.x) / 2,
                            y: (a.y + b.y) / 2,
                        };
                        locations.insert(between.loc.clone(), pos);
                    }
                    _ => {}
                }
            }
        }
        format!("{}", locations.get("SHOVEL").unwrap())
    }

    type Output2 = String;

    fn part_2(input: &Self::Input) -> Self::Output2 {
        let mut problem = variables!();
        let mut variables = HashMap::new();
        let mut constraints = Vec::new();
        for instr in input {
            match instr {
                Instruction::At(at) => {
                    let (x, y) = add_vars(&mut variables, &mut problem, &at.loc);
                    constraints.push(constraint!(x == at.pos.x as f64));
                    constraints.push(constraint!(y == at.pos.y as f64));
                }
                Instruction::Offset(offset) => {
                    let (loc_x, loc_y) = add_vars(&mut variables, &mut problem, &offset.loc);
                    let (from_x, from_y) = add_vars(&mut variables, &mut problem, &offset.from);
                    constraints.push(constraint!(loc_x == from_x + offset.dx as f64));
                    constraints.push(constraint!(loc_y == from_y + offset.dy as f64));
                }
                Instruction::Between(between) => {
                    let (loc_x, loc_y) = add_vars(&mut variables, &mut problem, &between.loc);
                    let (a_x, a_y) = add_vars(&mut variables, &mut problem, &between.a);
                    let (b_x, b_y) = add_vars(&mut variables, &mut problem, &between.b);
                    constraints.push(constraint!(2 * loc_x == a_x + b_x));
                    constraints.push(constraint!(2 * loc_y == a_y + b_y));
                }
            }
        }
        let (x, y) = variables.get("X").unwrap();
        let solution = problem
            .minimise(0)
            .using(default_solver)
            .with_all(constraints)
            .solve()
            .unwrap();
        format!(
            "{},{}",
            solution.value(*x).round(),
            solution.value(*y).round()
        )
    }
}

#[cfg(test)]
#[expect(const_item_mutation)]
mod tests {
    use super::*;

    const INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_part1() {
        let parsed = Day07::parser(&mut INPUT).unwrap();
        assert_eq!(Day07::part_1(&parsed), "10185,13797".to_string());
    }

    #[test]
    fn test_parse_offset() {
        assert_eq!(
            parse_offset(&mut "G is +0,-0 from H").unwrap(),
            Offset {
                loc: "G".to_string(),
                dx: 0,
                dy: 0,
                from: "H".to_string()
            }
        );
    }
}
