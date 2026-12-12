use std::collections::{BinaryHeap, HashMap, HashSet};

use crate::day::Day;

#[derive(Clone)]
struct Room {
    name: u8,
    recursive: Vec<Vec<u8>>,
    mundane: Vec<Vec<u8>>,
    dists: Vec<Vec<i64>>,
}

impl Room {
    fn is_blocked(&self) -> bool {
        self.dists.iter().all(|row| row == &vec![-1, -1, -1, -1])
    }

    fn remove(&mut self, chars: &HashSet<u8>) {
        for i in 0..self.recursive.len() {
            for j in 0..self.recursive[i].len() {
                if chars.contains(&self.recursive[i][j]) {
                    self.recursive[i][j] = b'#';
                }
            }
        }
    }
}

impl From<&str> for Room {
    fn from(value: &str) -> Self {
        let parts = value.split("\n\n").collect::<Vec<_>>();
        let name = parts[0].trim().as_bytes()[6];
        let recursive = parts[1]
            .lines()
            .map(|line| line.trim().as_bytes().to_vec())
            .collect();
        let mundane = parts[2]
            .lines()
            .map(|line| line.trim().as_bytes().to_vec())
            .collect::<Vec<_>>();
        let mut dists = vec![vec![-1; 4]; 4];
        let size = mundane.len();
        let positions = [
            (size / 2, 0),
            (size - 1, size / 2),
            (size / 2, size - 1),
            (0, size / 2),
        ];
        for i in 0..4 {
            for j in 0..4 {
                if i == j {
                    continue;
                }

                let start = positions[i];
                let end = positions[j];
                let dist = Day12::bfs(&mundane, start, end);
                dists[i][j] = dist;
                dists[j][i] = dist;
            }
        }
        Self {
            name,
            recursive,
            mundane,
            dists,
        }
    }
}

pub struct Day12 {
    rooms: HashMap<u8, Room>,
}

impl Day12 {
    fn bfs(map: &[Vec<u8>], start: (usize, usize), end: (usize, usize)) -> i64 {
        let mut visited = HashSet::new();
        visited.insert(start);
        let mut queue = vec![start];
        let mut step = 0;
        while !queue.is_empty() {
            let mut new_queue = Vec::new();
            for (x, y) in queue {
                if end.0 == x && end.1 == y {
                    return step;
                }
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let new_x = x as i64 + dx;
                    let new_y = y as i64 + dy;
                    if new_x < 0
                        || new_x >= map[0].len() as i64
                        || new_y < 0
                        || new_y >= map.len() as i64
                    {
                        continue;
                    }

                    let new_x = new_x as usize;
                    let new_y = new_y as usize;
                    if visited.contains(&(new_x, new_y)) || map[new_y][new_x] != b'.' {
                        continue;
                    }
                    new_queue.push((new_x, new_y));
                    visited.insert((new_x, new_y));
                }
            }
            queue = new_queue;
            step += 1;
        }
        -1
    }

    fn dijkstra(graph: &[Vec<i64>], start: usize, end: usize) -> i64 {
        let mut heap = BinaryHeap::new();
        heap.push((0, start));
        let mut visited: HashSet<usize> = HashSet::new();
        while let Some((cur, v)) = heap.pop() {
            let cur = -cur;
            if v == end {
                return cur;
            }
            if visited.contains(&v) {
                continue;
            }

            visited.insert(v);
            for target in 0..graph.len() {
                if graph[v][target] != -1 && !visited.contains(&target) {
                    heap.push((-cur - graph[v][target], target));
                }
            }
        }
        -1
    }
}

impl Day for Day12 {
    type Output = i64;

    fn parse(input: &str) -> Self {
        let rooms = input
            .split("\n\n\n")
            .map(|block| Room::from(block))
            .map(|room| (room.name, room))
            .collect();
        Self { rooms }
    }

    fn part1(&self) -> Self::Output {
        let mut rooms = self.rooms.clone();
        let size = rooms.iter().next().unwrap().1.recursive.len();
        let indices = [
            (size / 2) * 4,
            ((size / 2) * size + size - 1) * 4 + 1,
            ((size - 1) * size + size / 2) * 4 + 2,
            (size / 2) * size * 4 + 3,
        ];
        for i in 0..9 {
            let mut graphs = HashMap::new();
            for (&name, room) in &rooms {
                let mut graph = vec![vec![-1; size * size * 4]; size * size * 4];
                for y in 0..size {
                    for x in 0..size {
                        if y < size - 1 {
                            graph[(y * size + x) * 4 + 2][((y + 1) * size + x) * 4] = 1;
                            graph[((y + 1) * size + x) * 4][(y * size + x) * 4 + 2] = 1;
                        }
                        if x < size - 1 {
                            graph[(y * size + x) * 4 + 1][(y * size + x + 1) * 4 + 3] = 1;
                            graph[(y * size + x + 1) * 4 + 3][(y * size + x) * 4 + 1] = 1;
                        }
                        let subroom = room.recursive[y][x];
                        let dists = &rooms[&subroom].dists;
                        for sub_i in 0..4 {
                            for sub_j in 0..4 {
                                graph[(y * size + x) * 4 + sub_i][(y * size + x) * 4 + sub_j] =
                                    dists[sub_i][sub_j];
                            }
                        }
                    }
                }
                graphs.insert(name, graph);
            }
            for (&name, room) in rooms.iter_mut() {
                for sub_i in 0..4 {
                    for sub_j in sub_i + 1..4 {
                        let d = Self::dijkstra(&graphs[&name], indices[sub_i], indices[sub_j]);
                        room.dists[sub_i][sub_j] = d;
                        room.dists[sub_j][sub_i] = d;
                    }
                }
            }
        }

        rooms[&b'T'].dists[1][3]
    }

    fn part2(&self) -> Self::Output {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"Room "T":

        92tt9
        2929t
        TTt2T
        ttt29
        99t9t

        ##.##
        ##..#
        ..#..
        #...#
        ##.##


        Room "t":

        t9tt9
        9t2tt
        t9t9t
        tt22t
        9tt29

        ##.##
        ##..#
        ..#..
        #..##
        ##.##


        Room "9":

        92229
        ttt9t
        t2ttt
        t9t29
        9tt9t

        ##.##
        ###.#
        ..#..
        #.###
        ##.##


        Room "2":

        92299
        222t2
        222t2
        9t222
        29229

        ##.##
        #..##
        ..#..
        ##..#
        ##.##"#;

    #[test]
    fn test_day12_part1() {
        assert_eq!(Day12::parse(INPUT).part1(), 19472200);
    }

    #[test]
    fn test_day12_part2() {
        assert_eq!(Day12::parse(INPUT).part2(), 0);
    }
}
