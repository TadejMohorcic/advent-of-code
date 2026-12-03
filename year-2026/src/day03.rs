use std::io;
use std::path::Path;

pub fn main() -> io::Result<()> {
    let tree_locations = parse_input("input/day03.txt")?;
    let part_one = find_squares(&tree_locations);
    let part_two = part_one + find_rotated_squares(&tree_locations);

    println!("--- Day 3: Foggy Forest ---");
    println!(" - Part one solution: {}", part_one);
    println!(" - Part two solution: {}\n", part_two);

    Ok(())
}

fn parse_input<P: AsRef<Path>>(filename: P) -> io::Result<Vec<Vec<usize>>> {
    let lines = crate::read_lines(filename)?;
    let mut tree_locations = Vec::new();

    for line in lines.map_while(Result::ok) {
        let trees = line
            .trim()
            .chars()
            .enumerate()
            .filter_map(|(i, c)| (c == '#').then_some(i))
            .collect();
        tree_locations.push(trees);
    }

    Ok(tree_locations)
}

fn find_squares(tree_locations: &[Vec<usize>]) -> i64 {
    let mut squares_found = 0;
    let grid_size = tree_locations.len();

    for (i, tree_row) in tree_locations.iter().enumerate() {
        for (j, tree) in tree_row.iter().enumerate() {
            for other_tree in &tree_row[j + 1..] {
                let distance = other_tree - tree;

                if i + distance < grid_size
                    && tree_locations[i + distance].binary_search(tree).is_ok()
                    && tree_locations[i + distance]
                        .binary_search(other_tree)
                        .is_ok()
                {
                    squares_found += 1;
                }
            }
        }
    }

    squares_found
}

fn find_rotated_squares(tree_locations: &[Vec<usize>]) -> i64 {
    let mut rotated_squares_found = 0;
    let grid_size = tree_locations.len();

    for (i, tree_row) in tree_locations.iter().enumerate() {
        for tree in tree_row {
            for (j, other_tree_row) in tree_locations[i + 1..].iter().enumerate() {
                for other_tree in other_tree_row {
                    if other_tree <= tree {
                        continue;
                    }

                    let distance = other_tree - tree;

                    if i + j + 1 + distance < grid_size
                        && *tree as i64 - (j + 1) as i64 >= 0
                        && tree_locations[i + j + 1 + distance]
                            .binary_search(&(other_tree - j - 1))
                            .is_ok()
                        && tree_locations[i + distance]
                            .binary_search(&(tree - j - 1))
                            .is_ok()
                    {
                        rotated_squares_found += 1;
                    }
                }
            }
        }
    }

    rotated_squares_found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let tree_locations = parse_input("input/day03-test.txt").unwrap();
        assert_eq!(find_squares(&tree_locations), 91);
    }

    #[test]
    fn part_two_example() {
        let tree_locations = parse_input("input/day03-test.txt").unwrap();
        assert_eq!(
            find_squares(&tree_locations) + find_rotated_squares(&tree_locations),
            196
        );
    }
}
