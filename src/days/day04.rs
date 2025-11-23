pub fn run() {
    println!(
        "Part 1: {}",
        part1(include_str!("../../inputs/day04/part1.txt"))
    );
    println!(
        "Part 2: {}",
        part2(include_str!("../../inputs/day04/part2.txt"))
    );
    println!(
        "Part 3: {}",
        part3(include_str!("../../inputs/day04/part3.txt"))
    );
}

fn part1(input: &str) -> i32 {
    let start: i32 = input.trim().split("\n").next().unwrap().parse().unwrap();
    let end: i32 = input.trim().split("\n").last().unwrap().parse().unwrap();
    return 2025 * start / end;
}

fn part2(input: &str) -> i64 {
    let start: f64 = input.trim().split("\n").next().unwrap().parse().unwrap();
    let end: f64 = input.trim().split("\n").last().unwrap().parse().unwrap();
    (10000000000000.0 * end / start).ceil() as i64
}

fn part3(input: &str) -> f64 {
    let lines: Vec<&str> = input.trim().split("\n").collect();
    let start: f64 = lines[0].parse().unwrap();
    let end: f64 = lines.last().unwrap().parse().unwrap();

    let other: Vec<(f64, f64)> = lines
        .iter()
        .skip(1)
        .take(lines.len() - 2)
        .map(|line| {
            let nums = line.split_once("|").unwrap();
            (nums.0.parse().unwrap(), nums.1.parse().unwrap())
        })
        .collect();

    let mut ticks = 100.0 * start;
    for (left, right) in other {
        ticks = ticks / left * right;
    }

    (ticks / end).round()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("128\n64\n32\n16\n8"), 32400);
        assert_eq!(part1("102\n75\n50\n35\n13"), 15888);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("128\n64\n32\n16\n8"), 625000000000);
        assert_eq!(part2("102\n75\n50\n35\n13"), 1274509803922);
    }

    #[test]
    fn test_part3() {
        assert_eq!(part3("5\n5|10\n10|20\n5"), 400.0);
        assert_eq!(part3("5\n7|21\n18|36\n27|27\n10|50\n10|50\n11"), 6818.0);
    }
}
