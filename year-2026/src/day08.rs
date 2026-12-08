use std::io;
use std::path::Path;

pub fn main() -> io::Result<()> {
    let (seed, password_start, password_length) = parse_input("input/day08.txt")?;
    let part_one = calculate_password(&seed, password_start, password_length);
    let part_two = calculate_password(&seed, 100000000000000 + password_start, password_length);

    println!("--- Day 8: Word Pass ---");
    println!(" - Part one solution: {}", part_one);
    println!(" - Part two solution: {}\n", part_two);

    Ok(())
}

fn parse_input<P: AsRef<Path>>(filename: P) -> io::Result<(String, i64, i64)> {
    let lines = crate::read_lines(filename)?;
    let mut seed = None;
    let mut password_start = None;
    let mut password_length = None;

    for (i, line) in lines.map_while(Result::ok).enumerate() {
        let value = line.trim().split(": ").nth(1).unwrap();

        match i {
            0 => seed = Some(value.to_owned()),
            1 => password_start = Some(value.parse::<i64>().unwrap()),
            2 => password_length = Some(value.parse::<i64>().unwrap()),
            _ => continue,
        }
    }

    Ok((
        seed.unwrap(),
        password_start.unwrap(),
        password_length.unwrap(),
    ))
}

fn calculate_step(index: i64, seed_length: i64) -> i64 {
    (1 + (1 + 8 * (index - seed_length)).isqrt()) / 2
}

fn triangular_number(n: i64) -> i64 {
    n * (n + 1) / 2
}

fn calculate_password(seed: &str, password_start: i64, password_length: i64) -> String {
    let mut password = String::new();
    let seed_length = seed.len() as i64;

    for mut index in password_start..password_start + password_length {
        while index > seed_length {
            let step = calculate_step(index - 1, seed_length);
            index = step + seed_length + triangular_number(step) - index;
        }

        password.push(seed.chars().nth((index - 1) as usize).unwrap());
    }

    password
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let (seed, password_start, password_length) = parse_input("input/day08-test.txt").unwrap();
        assert_eq!(
            calculate_password(&seed, password_start, password_length),
            "dceacbed".to_owned()
        );
    }

    #[test]
    fn part_two_example() {
        let (seed, password_start, password_length) = parse_input("input/day08-test.txt").unwrap();
        assert_eq!(
            calculate_password(&seed, 100000000000000 + password_start, password_length),
            "edebcaac".to_owned()
        );
    }
}
