use std::fs;
use std::path::Path;

/// Read a whole file into a string. Panics if the file cannot be read.
pub fn read_file<P: AsRef<Path>>(path: P) -> String {
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.as_ref().display()))
}

/// Read the puzzle input for a given day, e.g. `read_input(1)` = `input/01.txt`.
pub fn read_input(day: u32) -> String {
    read_file(format!("input/{day:02}.txt"))
}
