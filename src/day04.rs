#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

pub fn convert_to_colors(row: &str) -> Vec<Option<Color>> {
    let mut out: Vec<Option<Color>> = Vec::new();
    for c in row.chars() {
        let color = match c {
            'r' => Some(Color::R),
            'o' => Some(Color::O),
            'y' => Some(Color::Y),
            'g' => Some(Color::G),
            'b' => Some(Color::B),
            'v' => Some(Color::V),
            _ => None,
        };
        out.push(color);
    }
    out
}

pub fn parse_input(input: &str) -> Vec<Vec<Option<Color>>> {
    let rows: Vec<&str> = input.split('\n').filter(|l| !l.is_empty()).collect();
    let rows_parsed = rows.iter().map(|row| convert_to_colors(row)).collect();
    rows_parsed
}

pub fn check_substring(barcode: &Vec<Option<Color>>, size: usize) -> bool {
    for start in 0..size {
        let mut current_color: Option<Color> = None;
        let mut i = start;
        while i < barcode.len() {
            let next_color = barcode[i];
            current_color = match (current_color, next_color) {
                (None, x) => x,
                (Some(c), None) => Some(c),
                (Some(c), Some(k)) => {
                    if c == k {
                        Some(c)
                    } else {
                        return false;
                    }
                }
            };
            i += size;
        }
    }
    true
}
pub fn get_instructions(barcode: &Vec<Option<Color>>) -> u64 {
    for i in 1..barcode.len() {
        if check_substring(barcode, i) {
            return i as u64;
        }
    }
    barcode.len() as u64
}

pub fn part1(input: &str) -> Option<i64> {
    let rows = parse_input(input);
    let values: u64 = rows
        .iter()
        .map(|x| get_instructions(x))
        .collect::<Vec<u64>>()
        .iter()
        .sum();
    Some(values as i64)
}

pub fn part2(input: &str) -> Option<i64> {
    let one_big_row = parse_input(input).iter().flatten().copied().collect();
    Some(get_instructions(&one_big_row) as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_1() {
        let input = "rgbrgbrgbr";
        let colors = convert_to_colors(input);
        assert_eq!(get_instructions(&colors), 3);
    }
    #[test]
    fn test1_2() {
        let input = "?rv";
        let colors = convert_to_colors(input);
        assert_eq!(get_instructions(&colors), 2);
    }
    #[test]
    fn test1_3() {
        let input = "o??v???y";
        let colors = convert_to_colors(input);
        assert_eq!(get_instructions(&colors), 5);
    }
    #[test]
    fn test1_4() {
        let input = "??bg?v??";
        let colors = convert_to_colors(input);
        assert_eq!(get_instructions(&colors), 4);
    }
    #[test]
    fn test1_5() {
        let input = "??b?????";
        let colors = convert_to_colors(input);
        assert_eq!(get_instructions(&colors), 1);
    }
    #[test]
    fn test1_6() {
        let input = "???";
        let colors = convert_to_colors(input);
        assert_eq!(get_instructions(&colors), 1);
    }
}
