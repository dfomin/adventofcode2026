use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

use crate::day::Day;

pub struct Day1 {
    min: i64,
    max: i64,
}

impl Day1 {
    fn calculate<T>(heap: BinaryHeap<(T, i64)>) -> i64 {
        heap.iter().map(|(_, k)| k).product()
    }
}

impl Day for Day1 {
    type Output = i64;

    fn parse(input: &str) -> Self {
        let (max_heap, min_heap) = input
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(|line| line.parse::<i64>().unwrap())
            .fold(HashMap::new(), |mut acc: HashMap<i64, i64>, x| {
                *acc.entry(x).or_default() += 1;
                acc
            })
            .into_iter()
            .fold(
                (BinaryHeap::new(), BinaryHeap::new()),
                |(mut max_heap, mut min_heap), (k, v)| {
                    max_heap.push((Reverse(v), k));
                    if max_heap.len() > 3 {
                        max_heap.pop();
                    }

                    min_heap.push((v, k));
                    if min_heap.len() > 3 {
                        min_heap.pop();
                    }

                    (max_heap, min_heap)
                },
            );
        Self {
            max: Self::calculate(max_heap),
            min: Self::calculate(min_heap),
        }
    }

    fn part1(&self) -> i64 {
        self.max
    }

    fn part2(&self) -> i64 {
        self.min
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
    ";

    #[test]
    fn test_day1_part1() {
        assert_eq!(Day1::parse(INPUT).part1(), 186276);
    }

    #[test]
    fn test_day1_part2() {
        assert_eq!(Day1::parse(INPUT).part2(), 193050);
    }
}
