use std::collections::HashMap;

advent_of_code::solution!(1);

fn count_ids(input: &str) -> HashMap<u64, u64> {
    let mut counts = HashMap::new();
    for line in input.lines() {
        let Ok(num) = line.trim().parse::<u64>() else {
            continue;
        };
        counts.entry(num).and_modify(|e| *e += 1).or_insert(1);
    }
    counts
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut counts = count_ids(input).into_iter().collect::<Vec<_>>();
    counts.sort_by(|a, b| a.1.cmp(&b.1));
    let top_three_product = counts
        .into_iter()
        .rev()
        .take(3)
        .map(|(id, _count)| id)
        .product();
    Some(top_three_product)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = count_ids(input).into_iter().collect::<Vec<_>>();
    counts.sort_by(|a, b| a.1.cmp(&b.1));
    let bottom_three_product = counts.into_iter().take(3).map(|(id, _count)| id).product();
    Some(bottom_three_product)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
