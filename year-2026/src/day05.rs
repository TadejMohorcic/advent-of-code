use std::collections::HashSet;
use std::io;
use std::path::Path;

pub fn main() -> io::Result<()> {
    let buttons = parse_input("input/day05.txt")?;
    let mut cache_one = HashSet::new();
    find_all_values(&buttons, 0, 3, &mut cache_one, false);
    let part_one = cache_one.iter().sum::<i64>();
    let mut cache_two = HashSet::new();
    find_all_values(&buttons, 0, -1, &mut cache_two, true);
    let part_two = cache_two.iter().sum::<i64>();

    println!("--- Day 5: Rhythmic Factory ---");
    println!(" - Part one solution: {}", part_one);
    println!(" - Part two solution: {}\n", part_two);

    Ok(())
}

fn parse_input<P: AsRef<Path>>(filename: P) -> io::Result<Vec<(String, i64, i64)>> {
    let lines = crate::read_lines(filename)?;
    let mut buttons = Vec::new();

    for line in lines.map_while(Result::ok) {
        for button in line.split_whitespace() {
            let button = button.trim_start_matches("[").trim_end_matches("]");

            match button {
                x if x.len() == 1 => {
                    buttons.push(("add".to_string(), x.parse::<i64>().unwrap(), -1))
                }
                x if x.starts_with('*') => {
                    buttons.push(("mult".to_string(), x[1..].parse::<i64>().unwrap(), -1))
                }
                x if x.starts_with('/') => {
                    buttons.push(("div".to_string(), x[1..].parse::<i64>().unwrap(), -1))
                }
                "oct" => buttons.push(("oct".to_string(), -1, -1)),
                "bksp" => buttons.push(("bksp".to_string(), -1, -1)),
                x => {
                    let mut split = x.split("->");
                    buttons.push((
                        "repl".to_string(),
                        split.next().unwrap().parse::<i64>().unwrap(),
                        split.next().unwrap().parse::<i64>().unwrap(),
                    ));
                }
            }
        }
    }

    Ok(buttons)
}

fn replace_digits(n: i64, a: u8, b: u8) -> i64 {
    let from = (b'0' + a) as char;
    let to = (b'0' + b) as char;

    n.to_string()
        .replace(from, &to.to_string())
        .parse()
        .unwrap()
}

fn to_octal(mut n: i64) -> i64 {
    let mut digits = Vec::new();

    while n > 0 {
        digits.push(n % 8);
        n /= 8;
    }

    digits.iter().rev().fold(0, |acc, x| 10 * acc + x)
}

fn find_all_values(
    buttons: &[(String, i64, i64)],
    value: i64,
    button_presses: i64,
    cache: &mut HashSet<i64>,
    part: bool,
) {
    if part {
        if value.checked_ilog10().unwrap_or(0) + 1 > 4 || !cache.insert(value) {
            return;
        }
    } else {
        cache.insert(value);

        if button_presses == 0 {
            return;
        }
    }

    for (instruction, a, b) in buttons {
        let new_value = match instruction.as_str() {
            "add" => 10 * value + a,
            "mult" => value * a,
            "div" => value / a,
            "repl" => replace_digits(value, *a as u8, *b as u8),
            "oct" => to_octal(value),
            "bksp" => value / 10,
            _ => continue,
        };

        find_all_values(buttons, new_value, button_presses - 1, cache, part);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let buttons = parse_input("input/day05-test.txt").unwrap();
        let mut cache = HashSet::new();
        find_all_values(&buttons, 0, 3, &mut cache, false);
        assert_eq!(cache.iter().sum::<i64>(), 4268);
    }

    #[test]
    fn part_two_example() {
        let buttons = parse_input("input/day05-test.txt").unwrap();
        let mut cache = HashSet::new();
        find_all_values(&buttons, 0, -1, &mut cache, true);
        assert_eq!(cache.iter().sum::<i64>(), 35332647);
    }
}
