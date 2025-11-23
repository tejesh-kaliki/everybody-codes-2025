use std::collections::HashMap;

pub fn run() {
    println!(
        "Part 1: {}",
        part1(include_str!("../../inputs/day03/part1.txt"))
    );
    println!(
        "Part 2: {}",
        part2(include_str!("../../inputs/day03/part2.txt"))
    );
    println!(
        "Part 3: {}",
        part3(include_str!("../../inputs/day03/part3.txt"))
    );
}

fn parse_input(input: &str) -> Vec<i32> {
    input
        .trim()
        .split(',')
        .map(|num| num.parse().unwrap())
        .collect()
}

fn part1(input: &str) -> i32 {
    let mut nums = parse_input(input);

    nums.sort();
    nums.dedup();
    nums.iter().sum()
}

fn part2(input: &str) -> i32 {
    let mut nums = parse_input(input);
    nums.sort();
    nums.dedup();
    nums.iter().take(20).sum()
}

fn part3(input: &str) -> i32 {
    let nums = parse_input(input);
    let mut frequencies = HashMap::new();
    nums.iter()
        .for_each(|num| *frequencies.entry(num).or_insert(0) += 1);

    *frequencies.values().max().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "10,5,1,10,3,8,5,2,2";
        assert_eq!(part1(input), 29);
    }

    #[test]
    fn test_part2() {
        let input = "4,51,13,64,57,51,82,57,16,88,89,48,32,49,49,2,84,65,49,43,9,13,2,3,75,72,63,48,61,14,40,77";
        assert_eq!(part2(input), 781);
    }

    #[test]
    fn test_part3() {
        let input = "4,51,13,64,57,51,82,57,16,88,89,48,32,49,49,2,84,65,49,43,9,13,2,3,75,72,63,48,61,14,40,77";
        assert_eq!(part3(input), 3);
    }
}
