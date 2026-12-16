use std::collections::BTreeSet;

advent_of_code::solution!(3);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct XY(usize, usize);

struct TreeMap {
    trees: BTreeSet<XY>,
    size: XY,
}

impl TreeMap {
    fn parse(input: &str) -> TreeMap {
        let mut trees = BTreeSet::new();
        let mut size = XY(0, 0);
        for (y, row) in input.lines().enumerate() {
            for (x, spot) in row.bytes().enumerate() {
                match spot {
                    b'#' => {
                        trees.insert(XY(x, y));
                        size.0 = std::cmp::max(size.0, x);
                        size.1 = std::cmp::max(size.1, y);
                    }
                    _ => (),
                }
            }
        }
        TreeMap { trees, size }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut squares = 0;
    let map = TreeMap::parse(input);
    for y in 0..=map.size.1 {
        let mut trees_this_line: Vec<XY> = Vec::new();
        for x in 0..=map.size.0 {
            let tr_tree = XY(x, y);
            if map.trees.contains(&tr_tree) {
                for tl_tree in trees_this_line.iter() {
                    let distance = tr_tree.0 - tl_tree.0;
                    let br_tree = XY(tr_tree.0, tr_tree.1 + distance);
                    let bl_tree = XY(tl_tree.0, tl_tree.1 + distance);
                    if map.trees.contains(&br_tree) && map.trees.contains(&bl_tree) {
                        squares += 1;
                    }
                }
                trees_this_line.push(tr_tree);
            }
        }
    }
    Some(squares)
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
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
