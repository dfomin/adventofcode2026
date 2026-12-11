use crate::day::Day;

#[derive(Debug, Clone, Copy)]
enum Dir {
    UP,
    RIGHT,
    DOWN,
    LEFT,
}

impl Dir {
    fn to_shift(&self) -> (i64, i64) {
        match self {
            Self::UP => (0, -1),
            Self::RIGHT => (1, 0),
            Self::DOWN => (0, 1),
            Self::LEFT => (-1, 0),
        }
    }
}

enum NeighborState {
    FREE,
    UNAVAILABLE,
    WIRE,
}

pub struct Day9 {
    field: Vec<Vec<u8>>,
}

impl Day9 {
    fn neighbors(field: &[Vec<u8>], x: usize, y: usize) -> (Vec<usize>, Vec<usize>) {
        let mut free = Vec::new();
        let mut wires = Vec::new();
        for (i, dir) in [Dir::UP, Dir::RIGHT, Dir::DOWN, Dir::LEFT]
            .iter()
            .enumerate()
        {
            match Day9::check(&field, x, y, *dir) {
                NeighborState::FREE => free.push(i),
                NeighborState::WIRE => wires.push(i),
                _ => (),
            }
        }
        (free, wires)
    }

    fn possible_fills(field: &[Vec<u8>], x: usize, y: usize, components: &mut [usize]) -> Vec<u8> {
        if field[y][x] != b'.' {
            return Vec::new();
        }
        let mut result = Vec::new();
        let (free, wires) = Self::neighbors(field, x, y);
        if wires.len() == 2 {
            result.push(Self::dirs_to_char((wires[0], wires[1])));
        } else if wires.len() == 1 {
            let v1 = Self::index(field[0].len(), x, y, wires[0]);
            for f in free {
                let v2 = Self::index(field[0].len(), x, y, f);
                if Self::find(v1, components) != Self::find(v2, components) {
                    result.push(Self::dirs_to_char((wires[0], f)));
                }
            }
        } else {
            for i in 0..free.len() {
                let v1 = Self::index(field[0].len(), x, y, free[i]);
                for j in i + 1..free.len() {
                    let v2 = Self::index(field[0].len(), x, y, free[j]);
                    if Self::find(v1, components) != Self::find(v2, components) {
                        result.push(Self::dirs_to_char((free[i], free[j])));
                    }
                }
            }
        }
        result
    }

    fn dirs_to_char(dirs: (usize, usize)) -> u8 {
        let dirs = (dirs.0.min(dirs.1), dirs.0.max(dirs.1));
        match dirs {
            (0, 1) => b'L',
            (0, 2) => b'|',
            (0, 3) => b'J',
            (1, 2) => b'F',
            (1, 3) => b'-',
            (2, 3) => b'7',
            _ => panic!("Unexpected {:?}", dirs),
        }
    }

    fn char_to_dirs(ch: u8) -> Vec<Dir> {
        match ch {
            b'L' => vec![Dir::UP, Dir::RIGHT],
            b'|' => vec![Dir::UP, Dir::DOWN],
            b'J' => vec![Dir::UP, Dir::LEFT],
            b'F' => vec![Dir::RIGHT, Dir::DOWN],
            b'-' => vec![Dir::LEFT, Dir::RIGHT],
            b'7' => vec![Dir::LEFT, Dir::DOWN],
            _ => vec![],
        }
    }

    fn indices(width: usize, ch: u8, x: usize, y: usize) -> Vec<usize> {
        Self::char_to_dirs(ch)
            .iter()
            .map(|&dir| dir.to_shift())
            .map(|shift| ((y as i64 + shift.1) * width as i64 + x as i64 + shift.0) as usize)
            .collect()
    }

    fn index(width: usize, x: usize, y: usize, dir_index: usize) -> usize {
        let dir = [Dir::UP, Dir::RIGHT, Dir::DOWN, Dir::LEFT][dir_index];
        let (shift_x, shift_y) = dir.to_shift();
        ((y as i64 + shift_y) * width as i64 + (x as i64 + shift_x)) as usize
    }

    fn fill(field: &mut [Vec<u8>], components: &mut [usize], update_components: bool) {
        let mut changing = true;
        'mainloop: while changing {
            changing = false;

            if update_components {
                for i in 0..field.len() {
                    for j in 0..field[i].len() {
                        let indices = Self::char_to_dirs(field[i][j])
                            .iter()
                            .map(|dir| dir.to_shift())
                            .map(|shift| {
                                ((j as i64 + shift.0) as usize, (i as i64 + shift.1) as usize)
                            })
                            .collect::<Vec<_>>();
                        for (x, y) in indices {
                            if field[y][x] == b'.' {
                                Self::union(
                                    i * field[0].len() + j,
                                    y * field[0].len() + x,
                                    components,
                                );
                            }
                        }
                    }
                }
            }

            for i in 0..field.len() {
                for j in 0..field[i].len() {
                    if field[i][j] != b'.' {
                        continue;
                    }
                    let fills = Self::possible_fills(&field, j, i, components);
                    if fills.len() == 1 {
                        field[i][j] = fills[0];

                        changing = true;
                        continue 'mainloop;
                    }
                }
            }
        }
    }

    fn calculate(field: &[Vec<u8>]) -> i64 {
        let mut result = 0;
        for i in 0..field.len() {
            for j in 0..field[i].len() {
                let t = match field[i][j] {
                    b'|' => 2,
                    b'-' => 3,
                    b'F' => 5,
                    b'7' => 7,
                    b'L' => 11,
                    b'J' => 13,
                    _ => 0,
                };
                result += t * (1 + i + 1000 * j);
            }
        }
        result as i64
    }

    fn check(field: &[Vec<u8>], x: usize, y: usize, dir: Dir) -> NeighborState {
        match dir {
            Dir::UP => {
                if y == 0 {
                    NeighborState::UNAVAILABLE
                } else {
                    match field[y - 1][x] {
                        b'|' | b'F' | b'7' => NeighborState::WIRE,
                        b'.' => NeighborState::FREE,
                        _ => NeighborState::UNAVAILABLE,
                    }
                }
            }
            Dir::DOWN => {
                if y == field.len() - 1 {
                    NeighborState::UNAVAILABLE
                } else {
                    match field[y + 1][x] {
                        b'|' | b'L' | b'J' => NeighborState::WIRE,
                        b'.' => NeighborState::FREE,
                        _ => NeighborState::UNAVAILABLE,
                    }
                }
            }
            Dir::LEFT => {
                if x == 0 {
                    NeighborState::UNAVAILABLE
                } else {
                    match field[y][x - 1] {
                        b'-' | b'L' | b'F' => NeighborState::WIRE,
                        b'.' => NeighborState::FREE,
                        _ => NeighborState::UNAVAILABLE,
                    }
                }
            }
            Dir::RIGHT => {
                if x == field[0].len() - 1 {
                    NeighborState::UNAVAILABLE
                } else {
                    match field[y][x + 1] {
                        b'-' | b'7' | b'J' => NeighborState::WIRE,
                        b'.' => NeighborState::FREE,
                        _ => NeighborState::UNAVAILABLE,
                    }
                }
            }
        }
    }

    fn union(v1: usize, v2: usize, components: &mut [usize]) {
        let p1 = Self::find(v1, components);
        let p2 = Self::find(v2, components);
        components[p1] = p2;
    }

    fn find(v: usize, components: &mut [usize]) -> usize {
        if v != components[v] {
            components[v] = Self::find(components[v], components);
        }
        components[v]
    }
}

impl Day for Day9 {
    type Output = i64;

    fn parse(input: &str) -> Self {
        let mut field = input
            .lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .map(|line| line.as_bytes().to_vec())
            .collect::<Vec<Vec<u8>>>();
        let mut components = (0..field.len() * field[0].len()).collect::<Vec<_>>();
        Day9::fill(&mut field, &mut components, false);
        Self { field }
    }

    fn part1(&self) -> Self::Output {
        Day9::calculate(&self.field)
    }

    fn part2(&self) -> Self::Output {
        let mut field = self.field.clone();
        let mut components = (0..field.len() * field[0].len()).collect::<Vec<_>>();
        for i in 0..field.len() {
            for j in 0..field[i].len() {
                if field[i][j] != b'.' && field[i][j] != b'#' {
                    let indices = Self::indices(field[0].len(), field[i][j], j, i);
                    for index in indices {
                        Self::union(i * field[0].len() + j, index as usize, &mut components);
                    }
                }
            }
        }

        Self::fill(&mut field, &mut components, true);
        let mut components = (0..field.len() * field[0].len()).collect::<Vec<_>>();
        Self::fill(&mut field, &mut components, false);
        Day9::calculate(&field)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = "
        ...#..
        ......
        F...F.
        L..7..
        ......
        ...#..
    ";

    const INPUT2: &str = "
        F-7
        |#|
        L-J
    ";

    const INPUT3: &str = "
        ..........
        .|.F..|...
        ..|....-..
        ...L.F-..J
        L...#...-.
        .....-...|
        ..7#L..|..
        |.........
        ..||..-.-.
        ..........
    ";

    #[test]
    fn test_day9_part1() {
        assert_eq!(Day9::parse(INPUT1).part1(), 290521);
        assert_eq!(Day9::parse(INPUT2).part1(), 50104);
        assert_eq!(Day9::parse(INPUT3).part1(), 1853455);
    }

    #[test]
    fn test_day9_part2() {
        assert_eq!(Day9::parse(INPUT1).part2(), 662985);
        assert_eq!(Day9::parse(INPUT2).part2(), 50104);
        assert_eq!(Day9::parse(INPUT3).part2(), 2663193);
    }
}
