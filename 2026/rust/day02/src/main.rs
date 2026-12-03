use day02::get_distance_traveled_in_waypoints;

fn main() {
    let input = include_str!("./input.txt").trim();
    let part1 = get_distance_traveled_in_waypoints(input.to_owned());

    println!("Day 02, Part 1: {part1}");
}
