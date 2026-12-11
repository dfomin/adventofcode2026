use std::collections::{BinaryHeap, HashMap};

use crate::day::Day;

struct Region {
    field: Vec<Vec<u8>>,
    dists: Vec<Vec<i64>>,
}

impl Region {
    fn bfs(&mut self) {
        let (w, h) = (self.field[0].len(), self.field.len());
        self.dists = vec![vec![-1; w]; h];
        let mut positions = Vec::new();
        for i in 0..h {
            for j in 0..w {
                if self.field[i][j] == b'S' {
                    positions.push((j, i));
                }
            }
        }
        for (x, y) in positions {
            let mut queue = vec![(x, y)];
            self.dists[y][x] = 0;
            let mut step = 1;
            while !queue.is_empty() {
                let mut new_queue = Vec::new();
                for (x, y) in queue {
                    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                        let new_x = (x as i64 + dx) as usize;
                        let new_y = (y as i64 + dy) as usize;
                        if self.dists[new_y][new_x] != -1 || self.field[new_y][new_x] == b'#' {
                            continue;
                        }

                        new_queue.push((new_x, new_y));
                        self.dists[new_y][new_x] = step;
                    }
                }
                queue = new_queue;
                step += 1;
            }
        }
    }

    fn h(&self) -> usize {
        self.field.len()
    }

    fn w(&self) -> usize {
        self.field[0].len()
    }

    fn dists(&self, positions: &[(usize, usize)]) -> (i64, i64) {
        (
            positions.iter().map(|&(x, y)| self.dists[y][x]).sum(),
            positions
                .iter()
                .map(|&(x, y)| self.dists[y][x])
                .max()
                .unwrap(),
        )
    }
}

pub struct Day10 {
    regions: Vec<Region>,
}

impl Day10 {
    fn dfs_group(region: &Region, positions: Vec<(usize, usize)>) -> i64 {
        let mut heap = BinaryHeap::new();
        heap.push((-region.dists(&positions).0, 0, positions));
        let mut record = i64::MAX;
        let mut visited = HashMap::new();
        while let Some((dist, steps, positions)) = heap.pop() {
            if steps >= record {
                continue;
            }
            if region.dists(&positions).0 == 0 {
                record = record.min(steps);
                continue;
            }
            visited.insert(positions.clone(), steps);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let mut new_positions = Vec::new();
                for &(x, y) in &positions {
                    let mut new_x = (x as i64 + dx) as usize;
                    let mut new_y = (y as i64 + dy) as usize;
                    if region.field[new_y][new_x] == b'#' {
                        new_x = x;
                        new_y = y;
                    }
                    new_positions.push((new_x, new_y));
                }
                let (dist_sum, dist_max) = region.dists(&new_positions);
                if *visited.get(&new_positions).unwrap_or(&i64::MAX) <= steps + 1
                    || record <= steps + dist_max
                {
                    continue;
                }

                visited.insert(new_positions.clone(), steps + 1);
                heap.push((-dist_sum, steps + 1, new_positions));
            }
        }
        record
    }
}

impl Day for Day10 {
    type Output = i64;

    fn parse(input: &str) -> Self {
        let regions = input
            .split("\n\n")
            .map(|region| {
                region
                    .lines()
                    .map(|line| line.trim())
                    .filter(|line| !line.is_empty())
                    .map(|line| line.as_bytes().to_vec())
                    .collect()
            })
            .map(|region| {
                let mut region = Region {
                    field: region,
                    dists: Vec::new(),
                };
                region.bfs();
                region
            })
            .collect();
        Self { regions }
    }

    fn part1(&self) -> Self::Output {
        let mut result = 1;
        for region in &self.regions {
            let mut region_value = 0;
            for i in 0..region.h() {
                for j in 0..region.w() {
                    if region.field[i][j] == b'@' {
                        region_value += region.dists[i][j];
                    }
                }
            }
            result *= region_value;
        }
        result
    }

    fn part2(&self) -> Self::Output {
        let mut result = 1;
        for region in &self.regions {
            let mut starts = Vec::new();
            for i in 0..region.h() {
                for j in 0..region.w() {
                    if region.field[i][j] == b'@' {
                        starts.push((j, i));
                    }
                }
            }
            result *= Self::dfs_group(&region, starts);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "
        ###################
        #@#...#@....#@....#
        #.#.#.#.###.#.#####
        #...#.#.#.#.#.#...#
        #.#####.#.#.#.#.#.#
        #....S#...#S#...#S#
        ###################

        #########################
        #@..#.#@....#@..#.#@....#
        #.###.#.#####.#.#.#####.#
        #.....#.#...#.#.#.#.#...#
        #####.#.#.###.###.#.#.###
        #....S#....S#....S#....S#
        #########################

        #########################
        #@..#...#@....#.#@......#
        #.#.#.#.#.#####.#.#.#####
        #.#...#.#.#.....#.#.....#
        #.#######.#.###.#.#####.#
        #...#...#.#...#.#.#...#.#
        #.#.#.###.###.#.#.###.#.#
        #.#....S#.....#S#...#..S#
        #########################
    ";

    const INPUT1: &str = "
        ###########
        #@#.#@#...#
        #.#.#.###.#
        #.###.#.#.#
        #..S#....S#
        ###########
    ";

    #[test]
    fn test_day10_part1() {
        assert_eq!(Day10::parse(INPUT).part1(), 48384);
    }

    #[test]
    fn test_day10_part2() {
        // assert_eq!(Day10::parse(INPUT1).part2(), 7);
        assert_eq!(Day10::parse(INPUT).part2(), 21 * 16 * 34);
    }
}
