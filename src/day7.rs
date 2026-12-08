use std::collections::{HashMap, HashSet};

use crate::day::Day;

const EPS: f64 = 10e-3;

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

    fn exact_location(&self, map: &[(String, Location)]) -> (i64, i64) {
        match self {
            Self::Coords(x, y) => (*x, *y),
            Self::Rel(x, y, name) => {
                let index = map.iter().position(|v| &v.0 == name).unwrap();
                let coords = map[index].1.exact_location(map);
                (coords.0 + x, coords.1 + y)
            }
            Self::Between(name1, name2) => {
                let index1 = map.iter().position(|v| &v.0 == name1).unwrap();
                let coords1 = map[index1].1.exact_location(map);
                let index2 = map.iter().position(|v| &v.0 == name2).unwrap();
                let coords2 = map[index2].1.exact_location(map);
                ((coords1.0 + coords2.0) / 2, (coords1.1 + coords2.1) / 2)
            }
        }
    }

    fn names(&self) -> Vec<String> {
        match self {
            Self::Coords(_, _) => Vec::new(),
            Self::Rel(_, _, name) => vec![name.to_string()],
            Self::Between(name1, name2) => vec![name1.to_string(), name2.to_string()],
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
    map: Vec<(String, Location)>,
    locations: Vec<String>,
}

impl Day7 {
    fn gauss_jordan(mut matrix: Vec<Vec<f64>>) -> Vec<Option<f64>> {
        let mut row = 0;
        let mut col = 0;
        while row < matrix.len() && col < matrix[0].len() - 1 {
            let mut skip_column = false;
            if matrix[row][col].abs() < EPS {
                let mut swap_row = row;
                for j in row + 1..matrix.len() {
                    if matrix[j][col].abs() > EPS {
                        swap_row = j;
                        break;
                    }
                }
                if swap_row == row {
                    skip_column = true;
                } else {
                    matrix.swap(row, swap_row);
                }
            }

            if !skip_column {
                for j in (col..matrix[row].len()).rev() {
                    matrix[row][j] /= matrix[row][col];
                }

                for j in 0..matrix.len() {
                    if j == row {
                        continue;
                    }

                    if matrix[j][col].abs() > EPS {
                        let coeff = matrix[j][col] / matrix[row][col];
                        for k in 0..matrix[j].len() {
                            matrix[j][k] -= matrix[row][k] * coeff;
                        }
                    }
                    matrix[j][col] = 0.0;
                }

                row += 1;
            }
            col += 1;
        }

        let mut result = vec![None; matrix[0].len() - 1];
        for i in 0..matrix.len() {
            let mut non_zero = 0;
            let mut one = -1;
            for j in 0..matrix[i].len() - 1 {
                if (matrix[i][j] - 1.0).abs() < EPS {
                    if one != -1 {
                        one = -1;
                        break;
                    } else {
                        one = j as i64;
                    }
                }
                if matrix[i][j].abs() > EPS {
                    non_zero += 1;
                    if non_zero > 1 {
                        break;
                    }
                }
            }
            if one != -1 && non_zero == 1 {
                result[one as usize] = Some(matrix[i][matrix[i].len() - 1]);
            }
        }
        result
    }
}

impl Day for Day7 {
    type Output = String;

    fn parse(input: &str) -> Self {
        let (map, set) = input
            .lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .map(|line| (line.split_once(" ").unwrap().0, Location::from(line)))
            .fold((Vec::new(), HashSet::new()), |mut acc, (name, location)| {
                acc.1.insert(name.to_string());
                acc.1.extend(location.names().into_iter());
                acc.0.push((name.to_string(), location));
                acc
            });
        Self {
            map,
            locations: Vec::from_iter(set.into_iter()),
        }
    }

    fn part1(&self) -> Self::Output {
        let index = self.map.iter().position(|v| v.0 == "SHOVEL").unwrap();
        let coords = self.map[index].1.exact_location(&self.map);
        format!("{},{}", coords.0, coords.1)
    }

    fn part2(&self) -> Self::Output {
        let mut name_to_index = HashMap::new();
        for i in 0..self.locations.len() {
            name_to_index.insert(self.locations[i].to_string(), i);
        }
        let mut matrix_x = vec![vec![0.0; self.locations.len() + 1]; self.map.len()];
        let mut matrix_y = vec![vec![0.0; self.locations.len() + 1]; self.map.len()];
        let last = self.locations.len();
        for (i, (name, location)) in self.map.iter().enumerate() {
            let index = name_to_index[name];
            match location {
                Location::Coords(x, y) => {
                    matrix_x[i][index] = 1.0;
                    matrix_y[i][index] = 1.0;

                    matrix_x[i][last] = *x as f64;
                    matrix_y[i][last] = *y as f64;
                }
                Location::Rel(x, y, other) => {
                    let other_index = name_to_index[other];

                    matrix_x[i][index] = 1.0;
                    matrix_y[i][index] = 1.0;

                    matrix_x[i][other_index] = -1.0;
                    matrix_y[i][other_index] = -1.0;

                    matrix_x[i][last] = *x as f64;
                    matrix_y[i][last] = *y as f64;
                }
                Location::Between(other1, other2) => {
                    let other_index1 = name_to_index[other1];
                    let other_index2 = name_to_index[other2];

                    matrix_x[i][index] = 2.0;
                    matrix_y[i][index] = 2.0;

                    matrix_x[i][other_index1] = -1.0;
                    matrix_y[i][other_index1] = -1.0;

                    matrix_x[i][other_index2] = -1.0;
                    matrix_y[i][other_index2] = -1.0;
                }
            }
        }

        let index = name_to_index["X"];

        let x = Self::gauss_jordan(matrix_x);
        let y = Self::gauss_jordan(matrix_y);

        format!(
            "{},{}",
            x[index].unwrap().round() as i64,
            y[index].unwrap().round() as i64
        )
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
    fn test_day7_part2() {}
}
