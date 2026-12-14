use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    dbg!(input);
    let mut counts = HashMap::<u64, u64>::new();
    for line in input.lines() {
        let Ok(num) = line.trim().parse::<u64>() else {
            continue;
        };
        counts.entry(num).and_modify(|e| *e += 1).or_insert(1);
    }
    let mut top_three = [(0, 0), (0, 0), (0, 0)];
    for (id, count) in counts.iter() {
        if *count > top_three[0].1 {
            top_three[2] = top_three[1];
            top_three[1] = top_three[0];
            top_three[0] = (*id, *count);
        } else if *count > top_three[1].1 {
            top_three[2] = top_three[1];
            top_three[1] = (*id, *count);
        } else if *count > top_three[2].1 {
            top_three[2] = (*id, *count);
        }
    }
    dbg!(top_three);
    let result = top_three[0].0 * top_three[1].0 * top_three[2].0;
    Some(result)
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
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
