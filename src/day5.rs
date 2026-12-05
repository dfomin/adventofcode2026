use std::{collections::HashSet, usize};

use crate::day::Day;

#[derive(Debug, Clone)]
enum Op {
    Value(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Oct,
    Bksp,
}

impl Op {
    fn apply(&self, value: i64) -> i64 {
        match self {
            Op::Value(v) => value * 10 + v,
            Op::Multiply(v) => value * v,
            Op::Divide(v) => value / v,
            Op::Replace(old, new) => value
                .to_string()
                .replace(&old.to_string(), &new.to_string())
                .parse()
                .unwrap(),
            Op::Oct => format!("{:o}", value).parse().unwrap(),
            Op::Bksp => value / 10,
        }
    }
}

pub struct Day5 {
    ops: Vec<Op>,
}

impl Day5 {
    fn backtrack(value: i64, ops: &[Op], index: usize, result: &mut HashSet<i64>, limit: usize) {
        if value > 9999 || result.contains(&value) {
            return;
        }

        result.insert(value);

        if index == limit {
            return;
        }

        for op in ops {
            Self::backtrack(op.apply(value), ops, index + 1, result, limit);
        }
    }
}

impl Day for Day5 {
    type Output = i64;

    fn parse(input: &str) -> Self {
        let ops = input
            .trim()
            .split_whitespace()
            .map(|element| match element.as_bytes() {
                el if el[1] == b'b' => Op::Bksp,
                el if el[1] == b'o' => Op::Oct,
                el if el[2] == b'-' => Op::Replace((el[1] - b'0') as i64, (el[4] - b'0') as i64),
                el if el[1] == b'/' => Op::Divide((el[2] - b'0') as i64),
                el if el[1] == b'*' => Op::Multiply((el[2] - b'0') as i64),
                el => Op::Value((el[1] - b'0') as i64),
            })
            .collect();
        Self { ops }
    }

    fn part1(&self) -> Self::Output {
        let mut result = HashSet::new();
        Self::backtrack(0, &self.ops, 0, &mut result, 3);
        result.iter().sum()
    }

    fn part2(&self) -> Self::Output {
        let mut result = HashSet::new();
        Self::backtrack(0, &self.ops, 0, &mut result, usize::MAX);
        result.iter().sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_day5_part1() {
        assert_eq!(Day5::parse(INPUT).part1(), 4268);
    }

    #[test]
    fn test_day5_part2() {
        assert_eq!(Day5::parse(INPUT).part2(), 35332647);
    }
}
