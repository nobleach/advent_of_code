use std::collections::HashMap;

fn main() {
    let input = include_str!("./input.txt")
        .lines()
        .enumerate()
        .map(|(i, val)| (i, val.chars().collect()))
        .collect::<HashMap<isize, Vec<char>>>();
}
