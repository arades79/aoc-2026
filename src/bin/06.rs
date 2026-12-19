use std::collections::{HashMap, HashSet};

use pathfinding::directed::dijkstra::dijkstra;

advent_of_code::solution!(6);

type LightMap = HashMap<u64, HashSet<u64>>;
type LightChart = HashMap<u64, (u64, u64)>;

fn parse_map(input: &str) -> LightMap {
    let mut map = LightMap::new();
    for line in input.trim().lines() {
        let (left, rights) = line
            .trim()
            .split_once('-')
            .expect("Bad manual line! No '-'");
        let left = left.parse().expect("left of dash was not a number");
        for right in rights
            .split(',')
            .map(|right| right.parse().expect("Right side contains non-numbers"))
        {
            map.entry(left).or_default().insert(right);
            map.entry(right).or_default().insert(left);
        }
    }
    map
}

fn distance_to_corner(start: u64, map: &LightMap) -> Option<u64> {
    let (_path, distance) = dijkstra(
        &start,
        |node| {
            map.get(node)
                .expect("Node not in graph???")
                .clone()
                .into_iter()
                .map(|n| (n, 1u64))
        },
        |node| map.get(node).expect("Node not in graph???").len() == 2,
    )?;
    Some(distance)
}

pub fn part_one(input: &str) -> Option<u64> {
    let map = parse_map(input);
    let (center, connections) = map.iter().max_by(|(n1, _), (n2, _)| {
        distance_to_corner(**n1, &map).cmp(&distance_to_corner(**n2, &map))
    })?;
    println!("Center is probably {center} which is connected to {connections:?}");
    Some(*center)
}

fn chart_grid(map: &LightMap) -> Option<LightChart> {
    let mut chart = LightChart::new();
    let (corner_id, mut neighbors) = map
        .iter()
        .find(|(_id, connections)| connections.len() == 2)?;
    chart.insert(*corner_id, (0, 0));
    
    Some(chart)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
