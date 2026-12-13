mod day01;
mod day02;
mod day03;
mod day04;
mod day06;
mod util;

use std::process::ExitCode;

type Part = fn(&str) -> Option<i64>;

fn usage() -> ExitCode {
    eprintln!("usage: main <day> [part]");
    ExitCode::from(1)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let (day, part) = match args.as_slice() {
        // A non-numeric day falls back to 0, which is out of range.
        [_, day] => (day.parse::<u32>().unwrap_or(0), None),
        [_, day, part] => (day.parse::<u32>().unwrap_or(0), Some(part)),
        _ => return usage(),
    };
    if !(1..=25).contains(&day) {
        return usage();
    }

    let (part1, part2): (Part, Part) = match day {
        1 => (day01::part1, day01::part2),
        2 => (day02::part1, day02::part2),
        3 => (day03::part1, day03::part2),
        4 => (day04::part1, day04::part2),
        6 => (day06::part1, day06::part2),
        _ => {
            println!("day {day:02}: not implemented yet");
            return ExitCode::SUCCESS;
        }
    };

    let input = util::read_input(day);
    match part.map(String::as_str) {
        Some("1") => {
            let output = part1(&input);
            match output {
                Some(x) => println!("part 1: {}", x),
                None => println!("part 1: not implemented!"),
            }
        }
        Some("2") => {
            let output = part2(&input);
            match output {
                Some(x) => println!("part 2: {}", x),
                None => println!("part:2 not implemented!"),
            }
        }
        None => {
            let output1 = part1(&input);
            match output1 {
                Some(x) => println!("part 1: {}", x),
                None => println!("not implemented!"),
            }
            let output2 = part2(&input);
            match output2 {
                Some(x) => println!("part 2: {}", x),
                None => println!("part 2: not implemented!"),
            }
        }
        Some(_) => return usage(),
    }
    ExitCode::SUCCESS
}
