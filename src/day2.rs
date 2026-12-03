use crate::day::Day;

pub struct Day2 {
    colors: Vec<i64>,
}

impl Day for Day2 {
    type Output = i64;

    fn parse(input: &str) -> Self {
        let colors = input
            .trim()
            .bytes()
            .map(|ch| match ch {
                b'r' => 0,
                b'o' => 1,
                b'y' => 2,
                b'g' => 3,
                b'b' => 4,
                b'v' => 5,
                ch => panic!("Unexpected {}", ch),
            })
            .collect();
        Self { colors }
    }

    fn part1(&self) -> Self::Output {
        let mut cur = 0;
        let mut result = 0;
        for c in &self.colors {
            let mut prev = *c;
            if prev <= cur {
                prev += 6;
            }
            result += prev - cur;
            cur = *c;
        }
        result
    }

    fn part2(&self) -> Self::Output {
        let mut counter = [0i64; 6];
        for c in &self.colors {
            counter[*c as usize] += 1;
        }
        let mut result = counter[0] * 6;
        let mut cur = 0;
        for next in (1..6).rev() {
            if counter[next] > 0 {
                let mut step = next as i64 - cur;
                if step < 0 {
                    step += 6;
                }
                result += step;
                result += (counter[next] - 1) * 6;
                cur = next as i64;
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = "obbvb";
    const INPUT2: &str = "roygbv";
    const INPUT3: &str = "vbgyor";
    const INPUT4: &str = "vvvvvv";
    const INPUT5: &str = "rybryb";
    const INPUT6: &str = "vrvbvg";
    const INPUT7: &str = "groovyyoyo";
    const INPUT8: &str = "roygbvroygbvroygbv";

    #[test]
    fn test_day2_part1() {
        assert_eq!(Day2::parse(INPUT1).part1(), 16);
        assert_eq!(Day2::parse(INPUT2).part1(), 11);
        assert_eq!(Day2::parse(INPUT3).part1(), 30);
        assert_eq!(Day2::parse(INPUT4).part1(), 35);
    }

    #[test]
    fn test_day2_part2() {
        assert_eq!(Day2::parse(INPUT5).part2(), 32);
        assert_eq!(Day2::parse(INPUT6).part2(), 33);
        assert_eq!(Day2::parse(INPUT7).part2(), 55);
        assert_eq!(Day2::parse(INPUT8).part2(), 103);
    }
}
