use day01::{get_product_of_three_least_common, get_product_of_three_most_common};

fn main() {
    let input: Vec<_> = include_str!("./input.txt")
        .lines()
        .map(|i| i.parse::<i32>().unwrap())
        .collect();

    let part1 = get_product_of_three_most_common(input.clone());
    let part2 = get_product_of_three_least_common(input.clone());

    println!("Day 1, part 1: {}", part1);
    println!("Day 1, part 2: {}", part2);
}
