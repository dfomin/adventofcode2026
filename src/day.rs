use std::fmt::Display;

pub trait Day {
    type Output: Display;

    fn parse(input: &str) -> Self;
    fn part1(&self) -> Self::Output;
    fn part2(&self) -> Self::Output;
}
