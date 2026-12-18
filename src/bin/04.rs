advent_of_code::solution!(4);

fn print(instructions: &str, length: usize) -> String {
    instructions.chars().cycle().take(length).collect()
}

fn check(damaged_barcode: &str, repaired_barcode: &str) -> bool {
    for (d, r) in damaged_barcode.chars().zip(repaired_barcode.chars()) {
        if d != r && d != '?' {
            return false;
        }
    }
    true
}

const BARCODE_CHARS: [&str; 6] = ["r", "o", "y", "g", "b", "v"];

fn generate_possible_barcodes(damaged_barcode: &str) -> Vec<String> {
    let mut barcodes = vec![damaged_barcode.to_owned()];
    while barcodes
        .iter()
        .any(|barcode: &String| barcode.contains('?'))
    {
        let mut new_barcodes = vec![];
        for barcode in barcodes {
            if let Some(idx) = barcode.find('?') {
                for c in BARCODE_CHARS {
                    new_barcodes.push(barcode.replacen('?', c, 1));
                }
            } else {
                new_barcodes.push(barcode);
            }
        }
        barcodes = new_barcodes;
    }
    barcodes
}

fn shortest_instruction(damaged_barcode: &str) -> usize {
    for l in 1..damaged_barcode.len() {
        let partial_barcode = damaged_barcode.split_at(l).0;
        for instructions in generate_possible_barcodes(partial_barcode) {
            let repair_attempt = print(&instructions, damaged_barcode.len());
            if check(damaged_barcode, &repair_attempt) {
                return l;
            }
        }
    }
    damaged_barcode.len()
}

fn read_damaged_barcodes(input: &str) -> Vec<&str> {
    input.lines().collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let damaged_barcodes = read_damaged_barcodes(input);
    let shortest_sum: usize = damaged_barcodes.into_iter().map(shortest_instruction).sum();
    Some(shortest_sum as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let barcode = input.replace('\n', "");
    let shortest = shortest_instruction(barcode.trim());
    Some(shortest as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
