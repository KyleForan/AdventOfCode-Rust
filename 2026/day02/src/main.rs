use std::{cmp::Ordering, fs};

struct Solution {
    part1: i32,
    part2: i32,
}

enum RoadPattern {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

fn get_num_from_color(input: &str) -> Vec<i32> {
    input
        .chars()
        .map(|color| {
            let int = match color {
                'r' => RoadPattern::Red,
                'o' => RoadPattern::Orange,
                'y' => RoadPattern::Yellow,
                'g' => RoadPattern::Green,
                'b' => RoadPattern::Blue,
                'v' => RoadPattern::Violet,
                _ => {
                    panic!("Invalid Input");
                }
            } as i32;
            int
        })
        .collect()
}

fn get_robot_distance(input: &str) -> i32 {
    let instructions = get_num_from_color(input);

    let mut curr: i32 = 0;
    let mut total: i32 = 0;

    for inst in instructions {
        total += match inst.cmp(&curr) {
            Ordering::Equal => 6,
            Ordering::Greater => inst - curr,
            Ordering::Less =>  6 - curr + inst,
        };

        curr = inst
    }

    total
}
fn sort_colors(input: &str) -> String {
    let mut chars: Vec<char> = input.chars().collect();
    chars.sort_by_key(|c| match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => 6,
    });
    chars.iter().collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = fs::read_to_string("./inputs/input.txt")?;
    let input = file.lines();
    let mut solution = Solution { part1: 0, part2: 0 };

    for line in input {
        solution.part1 += get_robot_distance(line) as i32;

        let sorted_instructions: String = sort_colors(line);
        solution.part2 += get_robot_distance(&sorted_instructions) as i32;
    }

    println!("{}", solution.part1);
    println!("{}", solution.part2);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_1() {
        let input = "roygbv";
        let total = get_robot_distance(input);

        assert_eq!(total, 11)
    }

    #[test]
    fn test_example_2() {
        let input = "vbgyor";
        let total = get_robot_distance(input);

        assert_eq!(total, 30)
    }

    #[test]
    fn test_example_3() {
        let input = "vvvvvv";
        let total = get_robot_distance(input);

        assert_eq!(total, 35)
    }

    #[test]
    fn test_example_4() {
        let input = "vrvbvg";
        let total = sort_colors(input);

        assert_eq!(total, "rvvvbg")
    }
}
