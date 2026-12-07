use std::collections::HashMap;

use crate::day::Day;

enum Location {
    Coords(i64, i64),
    Rel(i64, i64, String),
    Between(String, String),
}

impl Location {
    fn parse_coords(value: &str) -> (i64, i64) {
        let t = value.split_once(",").unwrap();
        (t.0.parse().unwrap(), t.1.parse().unwrap())
    }

    fn exact_location(&self, map: &HashMap<String, Location>) -> (i64, i64) {
        match self {
            Self::Coords(x, y) => (*x, *y),
            Self::Rel(x, y, name) => {
                let coords = map[name].exact_location(map);
                (coords.0 + x, coords.1 + y)
            }
            Self::Between(name1, name2) => {
                let coords1 = map[name1].exact_location(map);
                let coords2 = map[name2].exact_location(map);
                ((coords1.0 + coords2.0) / 2, (coords1.1 + coords2.1) / 2)
            }
        }
    }
}

impl From<&str> for Location {
    fn from(value: &str) -> Self {
        let (_, rest) = value.split_once(" is ").unwrap();
        if let Some((coords, rel_location)) = rest.split_once(" from ") {
            let coords = Self::parse_coords(coords);
            Self::Rel(coords.0, coords.1, rel_location.to_string())
        } else if let Some((_, points)) = value.split_once("between ") {
            let (name1, name2) = points.split_once(" and ").unwrap();
            Self::Between(name1.to_string(), name2.to_string())
        } else {
            let (_, coords) = rest.split_once("at ").unwrap();
            let coords = Self::parse_coords(coords);
            Self::Coords(coords.0, coords.1)
        }
    }
}

pub struct Day7 {
    map: HashMap<String, Location>,
}

impl Day for Day7 {
    type Output = String;

    fn parse(input: &str) -> Self {
        let map = input
            .lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .map(|line| (line.split_once(" ").unwrap().0, Location::from(line)))
            .fold(HashMap::new(), |mut acc, (name, location)| {
                acc.insert(name.to_string(), location);
                acc
            });
        Self { map }
    }

    fn part1(&self) -> Self::Output {
        let coords = self.map["SHOVEL"].exact_location(&self.map);
        format!("{},{}", coords.0, coords.1)
    }

    fn part2(&self) -> Self::Output {
        let coords = self.map["X"].exact_location(&self.map);
        format!("{},{}", coords.0, coords.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B
    ";

    #[test]
    fn test_day7_part1() {
        assert_eq!(Day7::parse(INPUT).part1(), "10185,13797");
    }

    #[test]
    fn test_day7_part2() {
        assert_eq!(Day7::parse(INPUT).part2(), "");
    }
}
