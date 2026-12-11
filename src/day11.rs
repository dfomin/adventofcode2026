use std::{
    cmp::{self, Ordering},
    collections::{HashMap, HashSet},
};

use crate::day::Day;

#[derive(Debug, Clone, Copy)]
enum Condition {
    Less(i64),
    More(i64),
}

impl Condition {
    fn check(&self, acc: i64) -> bool {
        match *self {
            Self::Less(value) => acc < value,
            Self::More(value) => acc > value,
        }
    }
}

impl From<&str> for Condition {
    fn from(value: &str) -> Self {
        if let Some((_, more)) = value.split_once(" > ") {
            Self::More(more.parse::<i64>().unwrap())
        } else if let Some((_, less)) = value.split_once(" < ") {
            Self::Less(less.parse::<i64>().unwrap())
        } else {
            panic!("Unexpected {}", value);
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Statement {
    Add(i64, Option<Condition>),
    Sub(i64, Option<Condition>),
}

impl Statement {
    fn apply(&self, acc: i64) -> i64 {
        match *self {
            Statement::Add(value, Some(condition)) => {
                if condition.check(acc) {
                    acc + value
                } else {
                    acc
                }
            }
            Statement::Add(value, None) => acc + value,
            Statement::Sub(value, Some(condition)) => {
                if condition.check(acc) {
                    value - acc
                } else {
                    acc
                }
            }
            Statement::Sub(value, None) => value - acc,
        }
    }

    fn apply_interval(&self, interval: &Interval) -> Vec<Interval> {
        match self {
            Statement::Add(value, None) => vec![Interval {
                left: interval.left.add(*value),
                right: interval.right.add(*value),
            }],
            Statement::Add(value, Some(condition)) => match condition {
                Condition::Less(less) => {
                    let pair = interval.split(*less);
                    let mut result = Vec::new();
                    if let Some(first) = pair.0 {
                        result.push(Interval {
                            left: first.left.add(*value),
                            right: first.right.add(*value),
                        });
                    }
                    if let Some(second) = pair.1 {
                        result.push(second);
                    }
                    result
                }
                Condition::More(more) => {
                    let pair = interval.split(*more + 1);
                    let mut result = Vec::new();
                    if let Some(first) = pair.0 {
                        result.push(first);
                    }
                    if let Some(second) = pair.1 {
                        result.push(Interval {
                            left: second.left.add(*value),
                            right: second.right.add(*value),
                        });
                    }
                    result
                }
            },
            Statement::Sub(value, None) => vec![Interval {
                left: interval.right.sub(*value),
                right: interval.left.sub(*value),
            }],
            Statement::Sub(value, Some(condition)) => match condition {
                Condition::Less(less) => {
                    let pair = interval.split(*less);
                    let mut result = Vec::new();
                    if let Some(first) = pair.0 {
                        result.push(Interval {
                            left: first.right.sub(*value),
                            right: first.left.sub(*value),
                        });
                    }
                    if let Some(second) = pair.1 {
                        result.push(second);
                    }
                    result
                }
                Condition::More(more) => {
                    let pair = interval.split(*more + 1);
                    let mut result = Vec::new();
                    if let Some(first) = pair.0 {
                        result.push(first);
                    }
                    if let Some(second) = pair.1 {
                        result.push(Interval {
                            left: second.right.sub(*value),
                            right: second.left.sub(*value),
                        });
                    }
                    result
                }
            },
        }
    }

    fn apply_opposite(&self, accs: HashSet<i64>) -> HashSet<i64> {
        let mut result = HashSet::new();
        for acc in accs {
            match *self {
                Statement::Add(value, Some(condition)) => {
                    let target = acc - value;
                    if condition.check(target) {
                        result.insert(target);
                    }
                    if !condition.check(acc) {
                        result.insert(acc);
                    }
                }
                Statement::Add(value, None) => {
                    result.insert(acc - value);
                }
                Statement::Sub(value, Some(condition)) => {
                    let target = value - acc;
                    if condition.check(target) {
                        result.insert(target);
                    }
                    if !condition.check(acc) {
                        result.insert(acc);
                    }
                }
                Statement::Sub(value, None) => {
                    result.insert(value - acc);
                }
            }
        }
        result
    }
}

impl From<&str> for Statement {
    fn from(value: &str) -> Self {
        let right = value.split_once("acc = ").unwrap().1;

        let (statement, condition) = if let Some((statement, condition)) = right.split_once(" if ")
        {
            (statement, condition)
        } else {
            (right, "")
        };

        let condition = if !condition.is_empty() {
            Some(Condition::from(condition))
        } else {
            None
        };

        if let Some((_, add)) = statement.split_once("acc + ") {
            Self::Add(add.parse::<i64>().unwrap(), condition)
        } else if let Some((sub, _)) = statement.split_once(" - acc") {
            Self::Sub(sub.parse::<i64>().unwrap(), condition)
        } else {
            panic!("Unexpected {}", statement);
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
enum Edge {
    MinusInf,
    PlusInf,
    Number(i64),
}

impl Edge {
    fn add(&self, value: i64) -> Self {
        match self {
            Edge::Number(v) => Edge::Number(v + value),
            edge => *edge,
        }
    }

    fn sub(&self, value: i64) -> Self {
        match self {
            Edge::MinusInf => Edge::PlusInf,
            Edge::PlusInf => Edge::MinusInf,
            Edge::Number(a) => Edge::Number(value - a),
        }
    }
}

impl Ord for Edge {
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        match (self, other) {
            (Self::MinusInf, Self::MinusInf) => Ordering::Equal,
            (Self::PlusInf, Self::PlusInf) => Ordering::Equal,
            (Self::MinusInf, _) => Ordering::Less,
            (Self::PlusInf, _) => Ordering::Greater,
            (_, Self::MinusInf) => Ordering::Greater,
            (_, Self::PlusInf) => Ordering::Less,
            (Self::Number(a), Self::Number(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for Edge {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Hash)]
struct Interval {
    left: Edge,
    right: Edge,
}

impl Interval {
    fn split(&self, less: i64) -> (Option<Interval>, Option<Interval>) {
        if self.right < Edge::Number(less) {
            (Some(self.clone()), None)
        } else if self.left >= Edge::Number(less) {
            (None, Some(self.clone()))
        } else {
            (
                Some(Interval {
                    left: self.left,
                    right: Edge::Number(less - 1),
                }),
                Some(Interval {
                    left: Edge::Number(less),
                    right: self.right,
                }),
            )
        }
    }
}

pub struct Day11 {
    statements: Vec<Statement>,
}

impl Day for Day11 {
    type Output = i64;

    fn parse(input: &str) -> Self {
        let statements = input
            .lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .map(|line| Statement::from(line))
            .collect();
        Self { statements }
    }

    fn part1(&self) -> Self::Output {
        let mut acc = 2026;
        for statement in &self.statements {
            acc = statement.apply(acc);
        }
        acc
    }

    fn part2(&self) -> Self::Output {
        let mut intervals = HashMap::new();
        intervals.insert(
            Interval {
                left: Edge::MinusInf,
                right: Edge::PlusInf,
            },
            1i64,
        );
        for (i, statement) in self.statements.iter().enumerate() {
            let mut new_intervals = HashMap::new();
            for (interval, count) in intervals {
                for new_interval in statement.apply_interval(&interval) {
                    *new_intervals.entry(new_interval).or_default() += count;
                }
            }
            intervals = new_intervals;
        }
        intervals
            .iter()
            .map(|(interval, count)| {
                if interval.left <= Edge::Number(2026) && interval.right >= Edge::Number(2026) {
                    *count
                } else {
                    0
                }
            })
            .sum::<i64>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "
        acc = acc + 48 if acc < 460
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
        acc = acc + -359
    ";

    #[test]
    fn test_day11_part1() {
        assert_eq!(Day11::parse(INPUT).part1(), 3545);
    }

    #[test]
    fn test_day11_part2() {
        assert_eq!(Day11::parse(INPUT).part2(), 40);
    }
}
