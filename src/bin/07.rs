use std::collections::{HashMap, HashSet, VecDeque};

use winnow::{
    Parser,
    ascii::{alpha1, dec_int},
    combinator::{alt, preceded},
};

advent_of_code::solution!(7);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Direction<'a> {
    At(i64, i64),
    From(i64, i64, &'a str),
    Between(&'a str, &'a str),
    Extends(&'a str, &'a str),
}

type DirectionGraph<'a> = HashMap<&'a str, HashSet<Direction<'a>>>;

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
        graph.entry(name).or_default().insert(direction);
    }
    graph
}

fn add_inverse_directions(directions: &mut DirectionGraph) {
    let mut inversions = Vec::new();
    for (source_id, direction) in directions
        .iter()
        .map(|(k, v)| v.into_iter().copied().map(|d| (*k, d)))
        .flatten()
    {
        match direction {
            Direction::At(_, _) => (),
            Direction::From(rx, ry, id) => {
                inversions.push((id, Direction::From(-rx, -ry, source_id)));
            }
            Direction::Between(start_id, end_id) => {
                inversions.push((end_id, Direction::Extends(start_id, source_id)));
                inversions.push((start_id, Direction::Extends(end_id, source_id)));
            }
            Direction::Extends(start_id, mid_id) => {
                inversions.push((mid_id, Direction::Between(start_id, source_id)));
                inversions.push((start_id, Direction::Extends(source_id, mid_id)));
            }
        };
    }
    for (id, direction) in inversions.into_iter() {
        directions.entry(id).or_default().insert(direction);
    }
}

fn resolve(id: &'static str, directions: &mut DirectionGraph) -> (i64, i64) {
    let mut coords = HashMap::new();
    let mut ids = VecDeque::new();
    ids.push_back(id);
    let mut dead_ids = vec![];
    loop {
        if let Some(coord) = coords.get(id) {
            return *coord;
        }
        println!("Need to find ids {ids:?}");
        let current_id = ids.back().copied().expect("Nowhere else to look!");
        println!("Looking for {current_id}");
        let instructions = directions
            .get(current_id)
            .cloned()
            .expect("Couldn't find an ID!");
        if instructions.is_empty() {
            ids.pop_back();
            dead_ids.push(current_id);
        }
        println!("{current_id} has directions {instructions:?}");
        let mut productive = false;
        'directions: for instruction in instructions {
            println!("Following instruction {instruction:?}");
            let resolved = match instruction {
                Direction::At(x, y) => (x, y),
                Direction::From(x, y, next_id) => {
                    let Some((rx, ry)) = coords.get(next_id) else {
                        if !ids.contains(&next_id) && !dead_ids.contains(&next_id) {
                            ids.push_back(next_id);
                            productive = true;
                        }
                        continue 'directions;
                    };
                    productive = true;
                    (x + rx, y + ry)
                }
                Direction::Between(next_id_1, next_id_2) => {
                    if let Some((x1, y1)) = coords.get(next_id_1)
                        && let Some((x2, y2)) = coords.get(next_id_2)
                    {
                        productive = true;
                        ((x1 + x2) / 2, (y1 + y2) / 2)
                    } else {
                        if !ids.contains(&next_id_1) && !dead_ids.contains(&next_id_1) {
                            ids.push_back(next_id_1);
                            productive = true;
                        }
                        if !ids.contains(&next_id_2) && !dead_ids.contains(&next_id_2) {
                            ids.push_back(next_id_2);
                            productive = true;
                        }
                        continue 'directions;
                    }
                }
                Direction::Extends(from_id, to_id) => {
                    if let Some((x1, y1)) = coords.get(from_id)
                        && let Some((x2, y2)) = coords.get(to_id)
                    {
                        productive = true;
                        let (rx, ry) = (x1 - x2, y1 - y2);
                        (x2 + rx, y2 + ry)
                    } else {
                        if !ids.contains(&from_id) && !dead_ids.contains(&from_id) {
                            ids.push_back(from_id);
                            productive = true;
                        }
                        if !ids.contains(&to_id) && !dead_ids.contains(&to_id) {
                            ids.push_back(to_id);
                            productive = true;
                        }
                        continue 'directions;
                    }
                }
            };
            println!("{current_id} is at {resolved:?}");
            coords.insert(current_id, resolved);
            ids.retain(|retain_id| *retain_id != current_id);
        }
        if !productive {
            dead_ids.push(current_id);
            ids.retain(|retain_id| *retain_id != current_id);
        }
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
    add_inverse_directions(&mut directions);
    let (x, y) = resolve("X", &mut directions);
    let coord_str = format!("{x},{y}");
    Some(coord_str)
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
