advent_of_code::solution!(2);

struct Robot(char);

impl Robot {
    const TAPE: &str = "roygbvroygbv";

    const fn new() -> Self {
        Robot('r')
    }

    fn step(&mut self, instruction: char) -> Option<u64> {
        let (_before, after) = Self::TAPE.split_once(self.0)?;
        let index = after.find(instruction)?;
        self.0 = instruction;
        Some(index as u64 + 1)
    }

    fn run_program(program: &str) -> Option<u64> {
        let mut steps = 0;
        let mut robot = Robot::new();
        for instruction in program.trim().chars() {
            steps += robot.step(instruction)?;
        }
        Some(steps)
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    Robot::run_program(input)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut letter_counts = [0u64; 6];
    for instruction in input.trim().chars() {
        match instruction {
            'r' => letter_counts[0] += 1,
            'o' => letter_counts[1] += 1,
            'y' => letter_counts[2] += 1,
            'g' => letter_counts[3] += 1,
            'b' => letter_counts[4] += 1,
            'v' => letter_counts[5] += 1,
            _ => (),
        }
    }
    let mut robot = Robot::new();
    let mut steps = 0;
    let mut get_steps = |index, instruction| -> Option<()> {
        if letter_counts[index] > 0 {
            steps += robot.step(instruction)?;
            steps += 6 * (letter_counts[index] - 1);
        }
        Some(())
    };
    get_steps(0, 'r')?;
    get_steps(5, 'v')?;
    get_steps(4, 'b')?;
    get_steps(3, 'g')?;
    get_steps(2, 'y')?;
    get_steps(1, 'o')?;
    Some(steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_case_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_one_case_two() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(11));
    }
    #[test]
    fn test_part_one_case_three() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_one_case_four() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two_case_one() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(32));
    }

    #[test]
    fn test_part_two_case_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(33));
    }
    #[test]
    fn test_part_two_case_three() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 7,
        ));
        assert_eq!(result, Some(55));
    }

    #[test]
    fn test_part_two_case_four() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 8,
        ));
        assert_eq!(result, Some(103));
    }
}
