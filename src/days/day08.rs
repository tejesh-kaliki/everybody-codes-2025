pub fn run() {
    let input = include_str!("../../inputs/day08/part1.txt");
    println!("Part 1: {}", part1(input, 32));
}

fn part1(input: &str, size: i8) -> i32 {
    let nums: Vec<i8> = input
        .trim()
        .split(',')
        .map(|n| n.parse().unwrap())
        .collect();

    let mut count = 0;
    for i in 0..nums.len() - 1 {
        if (nums[i] - nums[i + 1]).abs() == size / 2 {
            count += 1;
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("1,5,2,6,8,4,1,7,3", 8), 4);
    }
}
