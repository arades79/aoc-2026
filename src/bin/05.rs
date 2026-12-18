use std::{collections::HashSet, iter::repeat_n};

use itertools::Itertools;
use pathfinding::directed::bfs::bfs_reach;

use crate::Button::Multiply;

advent_of_code::solution!(5);

#[derive(Debug, Clone, Copy)]
enum Button {
    Number(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl Button {
    fn from_str(s: &str) -> Self {
        let delimitted = s.trim().trim_prefix("[").trim_suffix("]");
        if delimitted == "oct" {
            return Button::Octal;
        } else if delimitted == "bksp" {
            return Button::Backspace;
        } else if let Some(stripped) = delimitted.strip_prefix("*") {
            let number = stripped
                .parse()
                .expect("Multiply button number could not be parsed!");
            return Button::Multiply(number);
        } else if let Some(stripped) = delimitted.strip_prefix("/") {
            let number = stripped
                .parse()
                .expect("Divide button number could not be parsed!");
            return Button::Divide(number);
        } else if let Some((first, second)) = delimitted.split_once("->") {
            let first = first
                .parse()
                .expect("First replace button number could not be parsed!");
            let second = second
                .parse()
                .expect("Second replace button number could not be parsed!");
            return Button::Replace(first, second);
        } else {
            let number = delimitted
                .parse()
                .expect("Number button could not be parsed!");
            return Button::Number(number);
        }
    }
}

fn display_number(s: &String) -> u64 {
    s.parse().expect("Microwave was not displaying a number!")
}

fn press(display: &String, button: Button) -> String {
    let new = match button {
        Button::Number(n) => {
            if display == "0" {
                n.to_string()
            } else {
                format!("{}{}", display, n)
            }
        }
        Button::Multiply(n) => {
            let mut new: u64 = display_number(display);
            new *= n;
            new.to_string()
        }
        Button::Divide(n) => {
            let mut new = display_number(display);
            new /= n;
            new.to_string()
        }
        Button::Replace(r, n) => {
            let r = r.to_string();
            let n = n.to_string();
            display.replace(&r, &n)
        }
        Button::Octal => {
            let old = display_number(display);
            format!("{old:o}")
        }
        Button::Backspace => {
            let mut new = display.clone();
            new.pop();
            if new.is_empty() {
                new.push('0');
            }
            new
        }
    };
    if new.len() > 4 { display.clone() } else { new }
}

struct Microwave {
    display: String,
    buttons: Vec<Button>,
}

impl Microwave {
    fn new(buttons: Vec<Button>) -> Self {
        Self {
            display: String::from("0"),
            buttons,
        }
    }

    fn press(&mut self, button: Button) {
        self.display = press(&self.display, button);
    }

    fn clear(&mut self) {
        self.display = String::from("0");
    }
}

fn button_combos(buttons: &[Button], n_presses: usize) -> impl Iterator<Item = Vec<Button>> {
    repeat_n(buttons.iter().copied(), n_presses).multi_cartesian_product()
}

fn inner(input: &str, presses: usize) -> Option<u64> {
    let buttons: Vec<_> = input
        .split_ascii_whitespace()
        .map(Button::from_str)
        .collect();
    println!("Microwave has buttons {buttons:?}");
    println!("Getting unique values for up to {presses} button presses");
    let mut microwave = Microwave::new(buttons.clone());
    let mut accessible_states = HashSet::new();
    accessible_states.insert(
        microwave
            .display
            .parse()
            .expect("Microwave was not displaying a number!"),
    );
    for button_combo in button_combos(&buttons, presses) {
        microwave.clear();
        for button in button_combo {
            microwave.press(button);
            accessible_states.insert(
                microwave
                    .display
                    .parse()
                    .expect("Microwave was not displaying a number!"),
            );
        }
    }
    Some(accessible_states.iter().sum())
}

pub fn part_one(input: &str) -> Option<u64> {
    inner(input, 3)
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons: Vec<_> = input
        .split_ascii_whitespace()
        .map(Button::from_str)
        .collect();
    let reachable = bfs_reach(String::from("0"), |display| {
        let display = display.clone();
        buttons
            .iter()
            .copied()
            .map(move |button| press(&display, button))
    });
    let states: HashSet<String> = reachable.collect();
    println!("Found {} reachable display states", states.len());
    let total = states.iter().map(display_number).sum();
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
