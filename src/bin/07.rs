use std::collections::HashMap;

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
}

type DirectionGraph<'a> = HashMap<&'a str, Direction<'a>>;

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

fn parse_input<'a>(input: &'a str) -> Option<DirectionGraph<'a>> {
    input
        .trim()
        .lines()
        .into_iter()
        .map(|line| {
            direction
                .parse(line.trim())
                .inspect_err(|e| println!("Error:\n{e}"))
                .ok()
        })
        .collect()
}

fn resolve_missing_id<'a>(
    id: &str,
    directions: &DirectionGraph<'a>,
    exclude: &[&str],
) -> Option<Direction<'a>> {
    let (ref_id, ref_direction) = directions.iter().find(|(from_id, direction)| {
        println!("Seeing if direction {direction:?} for id {from_id} contains {id}");
        !exclude.contains(*from_id)
            && match direction {
                Direction::At(_, _) => false,
                Direction::From(_, _, other_id) => &id == other_id && !exclude.contains(other_id),
                Direction::Between(other_id1, other_id2) => {
                    other_id1 == &id
                        || other_id2 == &id
                            && !exclude.contains(other_id1)
                            && !exclude.contains(other_id2)
                }
            }
    })?;
    match ref_direction {
        Direction::At(_, _) => panic!("How tf did you get an absolute here???"),
        Direction::From(rx, ry, _) => Some(Direction::From(-*rx, -*ry, *ref_id)),
        Direction::Between(_, _) => panic!("FuckShitFuck I have to do math"),
    }
}

fn resolve(id: &'static str, directions: &mut DirectionGraph) -> (i64, i64) {
    let mut coords = HashMap::new();
    let mut ids = vec![id];
    loop {
        if let Some(coord) = coords.get(id) {
            return *coord;
        }
        let current_id = *ids.last().unwrap();
        println!("Looking for {current_id}");
        let instruction = directions
            .get(current_id)
            .copied()
            .or_else(|| {
                println!("{current_id} is not in map, attempting to find an alternative...");
                let resolved_instruction = resolve_missing_id(current_id, directions, &["X"])?;
                println!("{resolved_instruction:?}");
                directions.insert(current_id, resolved_instruction);
                Some(resolved_instruction)
            })
            .expect("Couldn't find an ID!");
        println!("Following instruction {instruction:?}");
        let resolved = match instruction {
            Direction::At(x, y) => (x, y),
            Direction::From(x, y, next_id) => {
                let Some((rx, ry)) = coords.get(next_id) else {
                    ids.push(next_id);
                    continue;
                };
                (x + rx, y + ry)
            }
            Direction::Between(next_id_1, next_id_2) => {
                let Some((x1, y1)) = coords.get(next_id_1) else {
                    ids.push(next_id_1);
                    continue;
                };
                let Some((x2, y2)) = coords.get(next_id_2) else {
                    ids.push(next_id_2);
                    continue;
                };
                ((x1 + x2) / 2, (y1 + y2) / 2)
            }
        };
        coords.insert(current_id, resolved);
        ids.pop();
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let mut directions = parse_input(input)?;
    let (x, y) = resolve("SHOVEL", &mut directions);
    let coord_str = format!("{x},{y}");
    Some(coord_str)
}

pub fn part_two(input: &str) -> Option<String> {
    let mut directions = parse_input(input)?;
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
