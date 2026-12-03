use crate::day::Day;

pub struct Day3 {
    field: Vec<Vec<u8>>,
}

impl Day3 {
    fn check(&self, x: i64, y: i64, w: i64, h: i64) -> bool {
        x >= 0 && x < w && y >= 0 && y < h && self.field[y as usize][x as usize] == b'#'
    }
}

impl Day for Day3 {
    type Output = i64;

    fn parse(input: &str) -> Self {
        let field = input
            .lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .map(|line| line.as_bytes().to_vec())
            .collect();
        Self { field }
    }

    fn part1(&self) -> Self::Output {
        let mut result = 0;
        for i in 0..self.field.len() {
            for j in 0..self.field[0].len() {
                if self.field[i][j] == b'.' {
                    continue;
                }
                for k in j + 1..self.field[0].len() {
                    let diff = k - j;
                    if i + diff >= self.field.len() {
                        break;
                    }
                    if self.field[i][k] == b'#'
                        && self.field[i + diff][j] == b'#'
                        && self.field[i + diff][k] == b'#'
                    {
                        result += 1;
                    }
                }
            }
        }
        result
    }

    fn part2(&self) -> Self::Output {
        let w = self.field[0].len() as i64;
        let h = self.field.len() as i64;
        let mut result = 0;
        for i in 0..h {
            for j in 0..w {
                if self.field[i as usize][j as usize] == b'.' {
                    continue;
                }
                for x in -w..w {
                    for y in -h..h {
                        if x == 0 && y == 0 {
                            continue;
                        }
                        if self.check(j + x, i + y, w, h)
                            && self.check(j - y, i + x, w, h)
                            && self.check(j + x - y, i + x + y, w, h)
                        {
                            result += 1;
                        }
                    }
                }
            }
        }
        result / 4
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = "
        #...#
        .....
        .....
        .....
        #...#
    ";

    const INPUT2: &str = "
        .#..#
        .....
        .....
        .#..#
        .....
    ";

    const INPUT3: &str = "
        .....
        .....
        .##..
        .##..
        .....
    ";

    const INPUT4: &str = "
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    ";

    const INPUT5: &str = "
        #..#
        .##.
        .##.
        #..#
    ";

    const INPUT6: &str = "
        #...#
        .....
        ..#.#
        .....
        #.#.#
    ";

    const INPUT7: &str = "
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#
    ";

    const INPUT8: &str = "
        .##..
        .##.#
        .....
        #.##.
        ..##.
    ";

    const INPUT9: &str = "
        #.#.#
        .....
        #.#.#
        .....
        #.#.#
    ";

    const INPUT10: &str = "
        #####
        #####
        #####
        #####
        #####
    ";

    const INPUT11: &str = "
        .#...
        ....#
        .....
        #....
        ...#.
    ";

    const INPUT12: &str = "
        ..#..
        .....
        #...#
        .....
        ..#..
    ";

    const INPUT13: &str = "
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....
    ";

    const INPUT14: &str = "
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#
    ";

    const INPUT15: &str = "
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..
    ";

    const INPUT16: &str = "
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    ";

    const INPUT17: &str = "
        #######
        #######
        #######
        #######
        #######
        #######
        #######
    ";

    #[test]
    fn test_day3_part1() {
        assert_eq!(Day3::parse(INPUT1).part1(), 1);
        assert_eq!(Day3::parse(INPUT2).part1(), 1);
        assert_eq!(Day3::parse(INPUT3).part1(), 1);
        assert_eq!(Day3::parse(INPUT4).part1(), 1);
        assert_eq!(Day3::parse(INPUT5).part1(), 2);
        assert_eq!(Day3::parse(INPUT6).part1(), 2);
        assert_eq!(Day3::parse(INPUT7).part1(), 2);
        assert_eq!(Day3::parse(INPUT8).part1(), 2);
        assert_eq!(Day3::parse(INPUT9).part1(), 5);
        assert_eq!(Day3::parse(INPUT10).part1(), 30);
    }

    #[test]
    fn test_day3_part2() {
        // assert_eq!(Day3::parse(INPUT11).part2(), 1);
        // assert_eq!(Day3::parse(INPUT12).part2(), 1);
        // assert_eq!(Day3::parse(INPUT13).part2(), 1);
        assert_eq!(Day3::parse(INPUT14).part2(), 6);
        assert_eq!(Day3::parse(INPUT15).part2(), 6);
        assert_eq!(Day3::parse(INPUT16).part2(), 5);
        assert_eq!(Day3::parse(INPUT17).part2(), 196);
    }
}
