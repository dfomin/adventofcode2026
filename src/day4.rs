use crate::day::Day;

pub struct Day4 {
    codes: Vec<Vec<u8>>,
}

impl Day4 {
    fn check(code: &[u8], start: usize, step: usize) -> bool {
        let mut ch: Option<u8> = None;
        for i in (start..code.len()).step_by(step) {
            if code[i] == b'?' {
                continue;
            }

            if let Some(prev) = ch {
                if prev != code[i] {
                    return false;
                }
            } else {
                ch = Some(code[i]);
            }
        }
        true
    }

    fn solve(code: &[u8]) -> i64 {
        for step in 1..code.len() {
            let mut correct = true;
            for start in 0..step {
                if !Self::check(code, start, step) {
                    correct = false;
                    break;
                }
            }
            if correct {
                return step as i64;
            }
        }
        code.len() as i64
    }
}

impl Day for Day4 {
    type Output = i64;

    fn parse(input: &str) -> Self {
        let codes = input
            .lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .map(|line| line.as_bytes().to_vec())
            .collect();
        Self { codes }
    }

    fn part1(&self) -> Self::Output {
        self.codes.iter().map(|code| Self::solve(code)).sum()
    }

    fn part2(&self) -> Self::Output {
        Self::solve(&self.codes.iter().flatten().copied().collect::<Vec<u8>>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = "
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???
    ";

    const INPUT2: &str = "
        rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r
    ";

    #[test]
    fn test_day4_part1() {
        assert_eq!(Day4::parse(INPUT1).part1(), 16);
    }

    #[test]
    fn test_day4_part2() {
        assert_eq!(Day4::parse(INPUT2).part2(), 16);
    }
}
