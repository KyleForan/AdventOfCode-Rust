use counter::Counter;
use std::fs;

struct Solution {
    part1: i32,
    part2: i32,
}

struct Frequency {
    set: Counter<i32>,
}

impl Frequency {
    fn new(lines: Vec<&str>) -> Self {
        let set = lines
            .iter()
            .filter_map(|line| line.parse::<i32>().ok())
            .collect::<Counter<_>>();

        Self { set }
    }

    fn most_common_product(&self, num: i32) -> i32 {
        self.set
            .most_common()
            .into_iter()
            .take(num as usize)
            .map(|(item, _)| item)
            .product::<i32>()
    }

    fn least_common_product(&self, num: i32) -> i32 {
        self.set
            .most_common()
            .into_iter()
            .rev()
            .take(num as usize)
            .map(|(item, _)| item)
            .product::<i32>()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = fs::read_to_string("./inputs/input.txt")?;
    let input = file.lines();
    let mut solution = Solution { part1: 0, part2: 0 };

    let frequency = Frequency::new(input.collect());

    solution.part1 = frequency.most_common_product(3);
    solution.part2 = frequency.least_common_product(3);

    println!("{}", solution.part1);
    println!("{}", solution.part2);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_1() {
        let file: String = fs::read_to_string("./inputs/sample.txt").unwrap();
        let lines = file.lines();

        let counter = Frequency::new(lines.collect());
        let total = counter.most_common_product(3);

        dbg!(total);
        assert_eq!(total, 186276);
    }

    #[test]
    fn test_example_2() {
        let file: String = fs::read_to_string("./inputs/sample.txt").unwrap();
        let lines = file.lines();

        let counter = Frequency::new(lines.collect());
        let total = counter.least_common_product(3);

        dbg!(total);
        assert_eq!(total, 193050);
    }
}
