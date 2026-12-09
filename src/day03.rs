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

pub fn part1(input: &str) -> String {
    squares(input).len().to_string()
}

pub fn part2(_input: &str) -> String {
    "not implemented".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_all_squares() {
        let input = "###\n###\n###\n";
        assert_eq!(part1(input), "5");
    }

    #[test]
    fn no_squares_without_corners() {
        let input = "#..\n.#.\n..#\n";
        assert_eq!(part1(input), "0");
    }
}
