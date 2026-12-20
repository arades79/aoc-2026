use std::collections::{HashMap, VecDeque};

use winnow::{
    Parser,
    ascii::{alpha1, dec_int},
    combinator::{alt, preceded},
};

advent_of_code::solution!(7);

#[derive(Clone, Copy, Debug)]
enum Direction<'a> {
    At(i64, i64),
    From(i64, i64, &'a str),
    Between(&'a str, &'a str),
    Extends(&'a str, &'a str),
}

type DirectionGraph<'a> = HashMap<&'a str, Vec<Direction<'a>>>;

fn direction<'a>(input: &mut &'a str) -> winnow::Result<(&'a str, Direction<'a>)> {
    let rel_zero_safe_dec_int = || alt((dec_int, "+0".map(|_| 0), "-0".map(|_| 0)));
    let coord_parser = || {
        (
            rel_zero_safe_dec_int(),
            preceded(",", rel_zero_safe_dec_int()),
        )
    };
    let at_parser = preceded("at ", coord_parser()).map(|(x, y)| Direction::At(x, y));
    let from_parser =
        (coord_parser(), preceded(" from ", alpha1)).map(|((x, y), id)| Direction::From(x, y, id));
    let between_parser = (preceded("between ", alpha1), preceded(" and ", alpha1))
        .map(|(id1, id2)| Direction::Between(id1, id2));
    let (name, command) = (
        alpha1,
        preceded(" is ", alt((at_parser, from_parser, between_parser))),
    )
        .parse_next(input)?;
    Ok((name, command))
}

fn parse_input<'a>(input: &'a str) -> DirectionGraph<'a> {
    let mut graph = DirectionGraph::new();
    for (name, direction) in input.trim().lines().into_iter().map(|line| {
        direction
            .parse(line.trim())
            .inspect_err(|e| println!("Error:\n{e}"))
            .unwrap()
    }) {
        graph.entry(name).or_default().push(direction);
    }
    graph
}

fn resolve_missing_id<'a>(
    id: &str,
    directions: &DirectionGraph<'a>,
    exclude: &[&str],
) -> Vec<Direction<'a>> {
    let reversible = |from_id: &str, direction| {
        !exclude.contains(&from_id)
            && match direction {
                Direction::At(_, _) => false,
                Direction::From(_, _, other_id) => id == other_id,
                Direction::Between(other_id1, other_id2) => {
                    (other_id1 == id && !exclude.contains(&other_id2))
                        || (other_id2 == id && !exclude.contains(&other_id2))
                }
                Direction::Extends(from_id, to_id) => {
                    (id == from_id && !exclude.contains(&to_id))
                        || (id == to_id && !exclude.contains(&from_id))
                }
            }
    };
    let mut synthetic_directions = Vec::new();
    for (ref_name, ref_directions) in directions.iter().filter(|(from_id, directions)| {
        // println!("Seeing if direction {directions:?} for id {from_id} contains {id}");
        directions
            .iter()
            .any(|direction| reversible(*from_id, *direction))
    }) {
        for direction in ref_directions {
            if !reversible(*ref_name, *direction) {
                continue;
            }
            let reversed = match direction {
                Direction::At(_, _) => continue,
                Direction::From(rx, ry, _) => Direction::From(-*rx, -*ry, *ref_name),
                Direction::Between(side_a, side_b) => {
                    let from = if *side_a == id { side_b } else { side_a };
                    Direction::Extends(*from, *ref_name)
                }
                Direction::Extends(_, _) => todo!(),
            };
            synthetic_directions.push(reversed)
        }
    }
    synthetic_directions
}

fn resolve(id: &'static str, directions: &mut DirectionGraph) -> (i64, i64) {
    let mut coords = HashMap::new();
    let mut ids = VecDeque::new();
    let mut checked_ids = vec![];
    loop {
        if let Some(coord) = coords.get(id) {
            return *coord;
        }
        println!("Need to find ids {ids:?}");
        let current_id = ids.pop_front().unwrap_or(id);
        println!("Looking for {current_id}");
        let instructions = directions
            .get(current_id)
            .cloned()
            .or_else(|| {
                println!("{current_id} is not in map, attempting to find an alternative...");
                let resolved_instructions =
                    resolve_missing_id(current_id, directions, ids.make_contiguous());
                println!("{resolved_instructions:?}");
                directions.insert(current_id, resolved_instructions.clone());
                Some(resolved_instructions)
            })
            .expect("Couldn't find an ID!");
        println!("{current_id} has directions {instructions:?}");
        'directions: for instruction in instructions {
            println!("Following instruction {instruction:?}");
            let resolved = match instruction {
                Direction::At(x, y) => (x, y),
                Direction::From(x, y, next_id) => {
                    let Some((rx, ry)) = coords.get(next_id) else {
                        if !ids.contains(&next_id) {
                            ids.push_back(next_id);
                        }
                        continue 'directions;
                    };
                    (x + rx, y + ry)
                }
                Direction::Between(next_id_1, next_id_2) => {
                    if let Some((x1, y1)) = coords.get(next_id_1)
                        && let Some((x2, y2)) = coords.get(next_id_2)
                    {
                        ((x1 + x2) / 2, (y1 + y2) / 2)
                    } else {
                        if !ids.contains(&next_id_1) {
                            ids.push_back(next_id_1);
                        }
                        if !ids.contains(&next_id_2) {
                            ids.push_back(next_id_2);
                        }
                        continue 'directions;
                    }
                }
                Direction::Extends(from_id, to_id) => {
                    if let Some((x1, y1)) = coords.get(from_id)
                        && let Some((x2, y2)) = coords.get(to_id)
                    {
                        let (rx, ry) = (x1 - x2, y1 - y2);
                        (x2 + rx, y2 + ry)
                    } else {
                        if !ids.contains(&from_id) {
                            ids.push_back(from_id);
                        }
                        if !ids.contains(&to_id) {
                            ids.push_back(to_id);
                        }
                        continue 'directions;
                    }
                }
            };
            println!("{current_id} is at {resolved:?}");
            coords.insert(current_id, resolved);
        }
        checked_ids.push(current_id);
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let mut directions = parse_input(input);
    let (x, y) = resolve("SHOVEL", &mut directions);
    let coord_str = format!("{x},{y}");
    Some(coord_str)
}

pub fn part_two(input: &str) -> Option<String> {
    let mut directions = parse_input(input);
    let (x, y) = resolve("X", &mut directions);
    let coord_str = format!("{x},{y}");
    Some(coord_str)
    // None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY)).unwrap();
        assert_eq!(result, "10185,13797");
    }
}
