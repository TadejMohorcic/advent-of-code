use std::io;
use std::path::Path;

pub fn main() -> io::Result<()> {
    let program = parse_input("input/day02.txt")?;
    let waypoints = String::from("roygbv");
    let rev_waypoints = String::from("vbgyo");
    let part_one = calculate_distance(&waypoints, &program);
    let part_two = calculate_longest_distance(&rev_waypoints, &program);

    println!("--- Day 2: Fulminating Farmland ---");
    println!(" - Part one solution: {}", part_one);
    println!(" - Part two solution: {}\n", part_two);

    Ok(())
}

fn parse_input<P: AsRef<Path>>(filename: P) -> io::Result<String> {
    let lines = crate::read_lines(&filename)?;
    let mut program = String::new();

    for line in lines.map_while(Result::ok) {
        program.push_str(line.trim());
    }

    Ok(program)
}

fn calculate_distance(waypoints: &str, program: &str) -> usize {
    let mut distance = 0;
    let mut previous = 0;

    for ch in program.chars() {
        if let Some(id) = waypoints.find(ch) {
            distance += (id + 5 - previous) % 6 + 1;
            previous = id;
        }
    }

    distance
}

fn calculate_longest_distance(waypoints: &str, program: &str) -> usize {
    let mut counts = [0usize; 256];

    for b in program.bytes() {
        counts[b as usize] += 1;
    }

    let mut distance = 6 * counts[b'r' as usize];
    let mut skip = 5;

    for b in waypoints.bytes() {
        let count = counts[b as usize];

        if count == 0 {
            skip -= 1;
            continue;
        }

        distance += 6 * (count - 1) + skip;
        skip = 5;
    }

    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let program = parse_input("input/day02-test1.txt").unwrap();
        let waypoints = String::from("roygbv");
        assert_eq!(calculate_distance(&waypoints, &program), 16);
    }

    #[test]
    fn part_two_example() {
        let program = parse_input("input/day02-test2.txt").unwrap();
        let rev_waypoints = String::from("vbgyo");
        assert_eq!(calculate_longest_distance(&rev_waypoints, &program), 32);
    }
}
