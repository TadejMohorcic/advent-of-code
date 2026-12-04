use std::collections::HashMap;
use std::io;
use std::path::Path;

pub fn main() -> io::Result<()> {
    let barcodes = parse_input("input/day04.txt")?;
    let part_one = find_minimum_instructions(&barcodes);
    let part_two = minimal_barcode_instruction(&barcodes.concat());

    println!("--- Day 4: Perilous Pier ---");
    println!(" - Part one solution: {}", part_one);
    println!(" - Part two solution: {}\n", part_two);

    Ok(())
}

fn parse_input<P: AsRef<Path>>(filename: P) -> io::Result<Vec<String>> {
    let lines = crate::read_lines(filename)?;
    let mut barcodes = Vec::new();

    for line in lines.map_while(Result::ok) {
        barcodes.push(line.trim().to_owned());
    }

    Ok(barcodes)
}

fn minimal_barcode_instruction(barcode: &str) -> usize {
    let n = barcode.len();
    let mut colors_visible: HashMap<char, Vec<usize>> = HashMap::new();

    for (i, ch) in barcode.chars().enumerate() {
        if ch != '?' {
            colors_visible.entry(ch).or_default().push(i);
        }
    }

    let m = colors_visible.len();

    if m < 2 {
        return 1;
    }

    for i in m..=n {
        let mut color_map: HashMap<usize, char> = HashMap::new();
        let mut success = true;

        'outer: for (color, ids) in &colors_visible {
            for id in ids {
                if let Some(c) = color_map.get(&(id % i))
                    && c != color
                {
                    success = false;
                    break 'outer;
                }

                color_map.insert(id % i, *color);
            }
        }

        if success {
            return i;
        }
    }

    0
}

fn find_minimum_instructions(barcodes: &[String]) -> usize {
    barcodes
        .iter()
        .map(|barcode| minimal_barcode_instruction(barcode))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let barcodes = parse_input("input/day04-test1.txt").unwrap();
        assert_eq!(find_minimum_instructions(&barcodes), 16);
    }

    #[test]
    fn part_two_example() {
        let barcodes = parse_input("input/day04-test2.txt").unwrap();
        assert_eq!(minimal_barcode_instruction(&barcodes.concat()), 16);
    }
}
