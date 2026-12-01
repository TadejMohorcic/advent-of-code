use std::collections::HashMap;
use std::io;
use std::path::Path;

pub fn main() -> io::Result<()> {
    let ids = parse_input("input/day01.txt")?;
    let part_one = find_items(&ids, true);
    let part_two = find_items(&ids, false);

    println!("--- Day 1: Dusty Shed ---");
    println!(" - Part one solution: {}", part_one);
    println!(" - Part two solution: {}\n", part_two);

    Ok(())
}

fn parse_input<P: AsRef<Path>>(filename: P) -> io::Result<Vec<i64>> {
    let lines = crate::read_lines(&filename)?;
    let mut ids = Vec::new();

    for line in lines.map_while(Result::ok) {
        ids.push(line.trim().parse::<i64>().unwrap());
    }

    Ok(ids)
}

fn find_items(ids: &[i64], most_common: bool) -> i64 {
    let mut frequency_count = HashMap::new();

    for &id in ids {
        *frequency_count.entry(id).or_insert(0) += 1;
    }

    let mut items: Vec<(i32, i64)> = frequency_count.iter().map(|(k, v)| (*v, *k)).collect();

    if most_common {
        items.sort_by(|a, b| b.cmp(a));
    } else {
        items.sort();
    }

    items.iter().take(3).map(|(_, k)| k).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let ids = parse_input("input/day01-test.txt").unwrap();
        assert_eq!(find_items(&ids, true), 186276);
    }

    #[test]
    fn part_two_example() {
        let ids = parse_input("input/day01-test.txt").unwrap();
        assert_eq!(find_items(&ids, false), 193050);
    }
}
