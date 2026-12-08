use crate::day::Day;

pub struct Day8 {
    seed: String,
    start: usize,
    length: usize,
}

impl Day8 {
    fn solve(seed: &str, start: usize, length: usize) -> String {
        let step = ((-1.0
            + (1.0 + 8.0 * (start as f64 + length as f64 - seed.len() as f64)).sqrt())
            / 2.0)
            .ceil() as usize;
        let mut result = String::new();
        for i in 0..length {
            let mut step = step;
            let mut total = (step + 1) * step / 2 + seed.len();
            let mut pos = start + i;
            while pos >= seed.len() {
                total -= step;
                if pos >= total {
                    let shift = pos - total;
                    pos = 2 * step - 2 - shift;
                }
                step -= 1;
            }
            result.push(seed.chars().collect::<Vec<_>>()[pos]);
        }
        result
    }
}

impl Day for Day8 {
    type Output = String;

    fn parse(input: &str) -> Self {
        let parts = input
            .lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .map(|line| line.split(": ").skip(1).next().unwrap())
            .collect::<Vec<_>>();
        Self {
            seed: parts[0].to_string(),
            start: parts[1].parse().unwrap(),
            length: parts[2].parse().unwrap(),
        }
    }

    fn part1(&self) -> Self::Output {
        Day8::solve(&self.seed, self.start - 1, self.length)
    }

    fn part2(&self) -> Self::Output {
        Day8::solve(&self.seed, self.start + 100000000000000 - 1, self.length)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "
        Seed: abcde
        Password start: 60
        Password length: 8
    ";

    #[test]
    fn test_day8_part1() {
        assert_eq!(Day8::parse(INPUT).part1(), "dceacbed");
    }

    #[test]
    fn test_day8_part2() {
        assert_eq!(Day8::parse(INPUT).part2(), "edebcaac");
    }
}
