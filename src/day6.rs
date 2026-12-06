use std::collections::{HashMap, HashSet};

use crate::day::Day;

#[derive(Clone)]
pub struct Day6 {
    graph: HashMap<i64, HashSet<i64>>,
}

impl Day6 {
    fn check(points: &[(i64, i64)], orig_points: &[(i64, i64)]) -> bool {
        points[1].0 - points[0].0 == orig_points[1].0 - orig_points[0].0
            && points[2].0 - points[0].0 == orig_points[2].0 - orig_points[0].0
            && points[1].1 - points[0].1 == orig_points[1].1 - orig_points[0].1
            && points[2].1 - points[0].1 == orig_points[2].1 - orig_points[0].1
    }

    fn find(&self, points: &[(i64, i64)], target: i64) -> (i64, i64) {
        let mut size = 1;
        while size * size != self.graph.len() {
            size += 1;
        }
        let mut map = vec![vec![-1; size]; size];
        let mut border = HashSet::new();
        for (k, v) in &self.graph {
            if v.len() < 4 {
                border.insert(k);
                if map[0][0] == -1 && v.len() == 2 {
                    map[0][0] = *k;
                }
            }
        }
        let mut used = HashSet::new();
        used.insert(map[0][0]);
        let mut pos = (1, 0);
        let mut prev = (0, 0);
        let mut orig_points = vec![(0, 0); 3];
        let mut target_coord = (0, 0);
        while used.len() < size * 4 - 4 {
            let point = *self
                .graph
                .get(&map[prev.1][prev.0])
                .unwrap()
                .iter()
                .filter(|v| border.contains(v) && !used.contains(v))
                .next()
                .unwrap();
            map[pos.1][pos.0] = point;
            used.insert(point);

            if map[pos.1][pos.0] < 4 {
                orig_points[map[pos.1][pos.0] as usize - 1] = (pos.0 as i64, pos.1 as i64);
            }
            if map[pos.1][pos.0] == target {
                target_coord = (pos.0 as i64, pos.1 as i64);
            }

            prev = pos;
            pos = if pos.1 == 0 && pos.0 < size - 1 {
                (pos.0 + 1, pos.1)
            } else if pos.0 == size - 1 && pos.1 < size - 1 {
                (pos.0, pos.1 + 1)
            } else if pos.1 == size - 1 && pos.0 > 0 {
                (pos.0 - 1, pos.1)
            } else {
                (pos.0, pos.1 - 1)
            };
        }
        for i in 1..size - 1 {
            for j in 1..size - 1 {
                map[i][j] = *self
                    .graph
                    .get(&map[i - 1][j])
                    .unwrap()
                    .intersection(self.graph.get(&map[i][j - 1]).unwrap())
                    .into_iter()
                    .filter(|point| !used.contains(point))
                    .next()
                    .unwrap();
                if map[i][j] < 4 {
                    orig_points[map[i][j] as usize - 1] = (j as i64, i as i64);
                }
                if map[i][j] == target {
                    target_coord = (j as i64, i as i64);
                }
                used.insert(map[i][j]);
            }
        }
        for x_coeff in [-1, 1] {
            for y_coeff in [-1, 1] {
                for swap in [true, false] {
                    if Self::check(
                        &points,
                        &orig_points
                            .iter()
                            .map(|(x, y)| {
                                if swap {
                                    (y * y_coeff, x * x_coeff)
                                } else {
                                    (x * x_coeff, y * y_coeff)
                                }
                            })
                            .collect::<Vec<_>>(),
                    ) {
                        if swap {
                            let x_diff = points[0].0 - orig_points[0].1 * y_coeff;
                            let y_diff = points[0].1 - orig_points[0].0 * x_coeff;
                            return (
                                target_coord.1 * y_coeff + x_diff,
                                target_coord.0 * x_coeff + y_diff,
                            );
                        } else {
                            let x_diff = points[0].0 - orig_points[0].0 * x_coeff;
                            let y_diff = points[0].1 - orig_points[0].1 * y_coeff;
                            return (
                                target_coord.0 * x_coeff + x_diff,
                                target_coord.1 * y_coeff + y_diff,
                            );
                        }
                    }
                }
            }
        }
        (0, 0)
    }
}

impl Day for Day6 {
    type Output = String;

    fn parse(input: &str) -> Self {
        let graph = input
            .lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .map(|line| line.split_once("-").unwrap())
            .fold(
                HashMap::new(),
                |mut acc: HashMap<i64, HashSet<i64>>, (source, destinations)| {
                    let source = source.parse().unwrap();
                    for destination in destinations.split(",") {
                        let destination = destination.parse().unwrap();
                        acc.entry(source).or_default().insert(destination);
                        acc.entry(destination).or_default().insert(source);
                    }
                    acc
                },
            );
        Self { graph }
    }

    fn part1(&self) -> Self::Output {
        let mut graph = self.graph.clone();
        while graph.len() > 1 {
            let mut to_remove = Vec::new();
            for (k, v) in &graph {
                if v.len() < 4 {
                    to_remove.push(*k);
                }
            }
            for k in &to_remove {
                let targets = graph.get(k).unwrap_or(&HashSet::new()).clone();
                for v in targets {
                    graph.get_mut(&v).unwrap().remove(k);
                }
                graph.remove(k).unwrap();
            }
        }
        graph.keys().next().unwrap().to_string()
    }

    fn part2(&self) -> Self::Output {
        let coord = self.find(&vec![(47, 30), (29, 59), (56, 35)], 2026);
        format!("{},{}", coord.0, coord.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
    ";

    #[test]
    fn test_day6_part1() {
        assert_eq!(Day6::parse(INPUT).part1(), "6");
    }

    #[test]
    fn test_day6_part2() {
        assert_eq!(
            Day6::parse(INPUT).find(&vec![(11, 20), (10, 22), (12, 20)], 7),
            (12, 22)
        );
    }
}
