use nalgebra::{Matrix3, Vector3};
use std::collections::{HashMap, HashSet};
use std::io;
use std::path::Path;

pub fn main() -> io::Result<()> {
    let graph = parse_input("input/day06.txt")?;
    let target_coordinates = [(1, 47, 30), (2, 29, 59), (3, 56, 35)].to_vec();
    let target = 2026;
    let part_one = find_center_element(&graph);
    let part_two = transform_coordinates(&graph, &target_coordinates, target).unwrap();

    println!("--- Day 6: Obscured Airfield ---");
    println!(" - Part one solution: {}", part_one);
    println!(" - Part two solution: {}\n", part_two);

    Ok(())
}

fn parse_input<P: AsRef<Path>>(filename: P) -> io::Result<HashMap<i64, HashSet<i64>>> {
    let lines = crate::read_lines(filename)?;
    let mut graph: HashMap<i64, HashSet<i64>> = HashMap::new();

    for line in lines.map_while(Result::ok) {
        let mut split = line.trim().split('-');
        let node: i64 = split.next().unwrap().parse().unwrap();

        for neighbour in split.next().unwrap().split(',') {
            let neighbour: i64 = neighbour.parse().unwrap();
            graph.entry(neighbour).or_default().insert(node);
            graph.entry(node).or_default().insert(neighbour);
        }
    }

    Ok(graph)
}

fn calculate_distances(graph: &HashMap<i64, HashSet<i64>>, start: i64) -> HashMap<i64, i64> {
    let mut distances = HashMap::new();
    let mut distance = 0;
    distances.insert(start, distance);
    distance += 1;
    let mut queue = Vec::new();

    if let Some(neighbours) = graph.get(&start) {
        for neighbour in neighbours {
            queue.push(*neighbour);
        }
    }

    while !queue.is_empty() {
        let mut next_queue = HashSet::new();

        for node in &queue {
            distances.insert(*node, distance);

            if let Some(neighbours) = graph.get(node) {
                for neighbour in neighbours {
                    if !distances.contains_key(neighbour) {
                        next_queue.insert(*neighbour);
                    }
                }
            }
        }

        if next_queue.is_empty() {
            break;
        }

        distance += 1;
        queue = next_queue.iter().copied().collect();
    }

    distances
}

fn assign_coordinates(graph: &HashMap<i64, HashSet<i64>>) -> HashMap<(i64, i64), i64> {
    let mut planar_graph = HashMap::new();
    let side_length = graph.len().isqrt() as i64 - 1;
    let mut corners: Vec<i64> = graph
        .iter()
        .filter_map(|(node, neighbours)| (neighbours.len() == 2).then_some(*node))
        .collect();

    corners.sort();

    let distances_a = calculate_distances(graph, corners[0]);
    let distances_b = if let Some(distance) = distances_a.get(&corners[1])
        && *distance == side_length
    {
        calculate_distances(graph, corners[1])
    } else {
        calculate_distances(graph, corners[2])
    };

    for node in graph.keys() {
        let da = distances_a[node];
        let db = distances_b[node];
        let x = (da + side_length - db) / 2;
        let y = (da + db - side_length) / 2;
        planar_graph.insert((x, y), *node);
    }

    planar_graph
}

fn find_center_element(graph: &HashMap<i64, HashSet<i64>>) -> i64 {
    let planar_graph = assign_coordinates(graph);
    let side_length = graph.len().isqrt() as i64 - 1;

    *planar_graph
        .get(&(side_length / 2, side_length / 2))
        .unwrap()
}

fn transform_coordinates(
    graph: &HashMap<i64, HashSet<i64>>,
    targets: &[(i64, i64, i64)],
    target: i64,
) -> Option<String> {
    let planar_graph = assign_coordinates(graph);
    let inverted_graph: HashMap<i64, (i64, i64)> = planar_graph
        .iter()
        .map(|(location, node)| (*node, *location))
        .collect();

    let matrix = Matrix3::from_row_iterator(targets.iter().flat_map(|&(node, _, _)| {
        let (x, y) = inverted_graph[&node];
        [x as f64, y as f64, 1.0]
    }));

    let b1 = Vector3::from_iterator(targets.iter().map(|&(_, x, _)| x as f64));
    let b2 = Vector3::from_iterator(targets.iter().map(|&(_, _, y)| y as f64));

    let sx = matrix.lu().solve(&b1)?;
    let sy = matrix.lu().solve(&b2)?;

    let (px, py) = inverted_graph[&target];
    let (px, py) = (px as f64, py as f64);
    let x = sx[0] * px + sx[1] * py + sx[2];
    let y = sy[0] * px + sy[1] * py + sy[2];

    Some(format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let graph = parse_input("input/day06-test.txt").unwrap();
        assert_eq!(find_center_element(&graph), 6);
    }

    #[test]
    fn part_two_example() {
        let graph = parse_input("input/day06-test.txt").unwrap();
        let target_coordinates = [(1, 11, 20), (2, 10, 22), (3, 12, 20)].to_vec();
        let target = 7;
        assert_eq!(
            transform_coordinates(&graph, &target_coordinates, target).unwrap(),
            "12,22".to_string()
        );
    }
}
