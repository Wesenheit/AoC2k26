#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn from_char(c: char) -> Option<Color> {
        match c {
            'r' => Some(Color::Red),
            'o' => Some(Color::Orange),
            'y' => Some(Color::Yellow),
            'g' => Some(Color::Green),
            'b' => Some(Color::Blue),
            'v' => Some(Color::Violet),
            _ => None,
        }
    }

    fn position(self) -> usize {
        self as usize
    }
}

pub fn part1(input: &str) -> String {
    let input = input.trim();
    let mut pos = 0usize;
    let mut sum = 0i64;
    for c in input.chars() {
        let to_look = Color::from_char(c)
            .unwrap_or_else(|| panic!("unknown color {c}"))
            .position();
        let diff = if to_look == pos {
            6
        } else {
            (to_look + 6 - pos) % 6
        };
        sum += diff as i64;
        pos = to_look;
    }
    sum.to_string()
}

pub fn part2(input: &str) -> String {
    input.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotates_forward_around_the_ring() {
        assert_eq!(part1("rggro\n"), (6 + 3 + 6 + 3 + 1).to_string());
    }

    #[test]
    fn part2_is_identity() {
        assert_eq!(part2("rgv"), "rgv");
    }
}
