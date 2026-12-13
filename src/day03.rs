use std::collections::{HashMap, HashSet};

pub type Coord = (i64, i64);

pub type Square = (Coord, Coord, Coord, Coord);

pub struct Grid<'a> {
    #[allow(dead_code)]
    pub size: usize,
    pub rows: Vec<&'a str>,
}

impl<'a> Grid<'a> {
    pub fn new(input: &'a str) -> Self {
        let rows: Vec<&str> = input.split('\n').filter(|l| !l.is_empty()).collect();
        let size = rows.first().map_or(0, |row| row.len());
        Grid { size, rows }
    }

    pub fn coords_of_char(&self, c: char) -> Vec<Coord> {
        let mut acc = Vec::new();
        for (y, row) in self.rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if ch == c {
                    acc.push((x as i64, y as i64));
                }
            }
        }
        acc
    }
}

pub fn hashes(input: &str) -> Vec<Coord> {
    Grid::new(input).coords_of_char('#')
}

pub fn squares(input: &str) -> Vec<Square> {
    let pts = hashes(input);
    let point_set: HashSet<Coord> = pts.iter().copied().collect();

    // Group the points by column.
    let mut by_x: HashMap<i64, Vec<i64>> = HashMap::new();
    for &(x, y) in &pts {
        by_x.entry(x).or_default().push(y);
    }

    let mut seen: HashSet<(i64, i64, i64)> = HashSet::new();
    let mut found: Vec<Square> = Vec::new();
    for &(x, y) in &pts {
        let Some(ys) = by_x.get(&x) else {
            continue;
        };
        for &y2 in ys {
            let d = y2 - y;
            if d <= 0 {
                continue;
            }
            for x2 in [x + d, x - d] {
                if point_set.contains(&(x2, y)) && point_set.contains(&(x2, y2)) {
                    let key = (x.min(x2), y.min(y2), (x2 - x).abs());
                    if seen.insert(key) {
                        found.push(((x, y), (x2, y), (x, y2), (x2, y2)));
                    }
                }
            }
        }
    }
    found
}

pub fn rotated_squares(input: &str) -> u64 {
    let pts = hashes(input);
    let point_set: HashSet<Coord> = pts.iter().copied().collect();

    let mut seen: HashSet<[Coord; 4]> = HashSet::new();
    let mut found: u64 = 0;
    for &(x1, y1) in &pts {
        for &(x2, y2) in &pts {
            if x1 == x2 && y1 == y2 {
                continue;
            }
            let diff_x = x2 - x1;
            let diff_y = y2 - y1;

            for (rot_x, rot_y) in [(-diff_y, diff_x), (diff_y, -diff_x)] {
                let p3 = (x1 + rot_x, y1 + rot_y);
                let p4 = (x2 + rot_x, y2 + rot_y);
                if point_set.contains(&p3) && point_set.contains(&p4) {
                    let mut verts = [(x1, y1), (x2, y2), p3, p4];
                    verts.sort();
                    if seen.insert(verts) {
                        found += 1;
                    }
                }
            }
        }
    }
    found
}

pub fn part1(input: &str) -> Option<i64> {
    Some(squares(input).len() as i64)
}

pub fn part2(input: &str) -> Option<i64> {
    Some(rotated_squares(input) as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_1() {
        let input = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
        assert_eq!(part1(input).unwrap(), 5);
    }

    #[test]
    fn test1_2() {
        let input = "#####\n#####\n#####\n#####\n#####";
        assert_eq!(part1(input).unwrap(), 30);
    }
    #[test]
    fn test2_1() {
        let input = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
        assert_eq!(part2(input).unwrap(), 5);
    }

    #[test]
    fn test2_2() {
        let input = "#######\n#######\n#######\n#######\n#######\n#######\n#######";
        assert_eq!(part2(input).unwrap(), 196);
    }
}
