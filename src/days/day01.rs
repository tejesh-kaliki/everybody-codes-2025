pub fn run() {
    println!(
        "Part 1: {}",
        part1(include_str!("../../inputs/day01/part1.txt"))
    );
    println!(
        "Part 2: {}",
        part2(include_str!("../../inputs/day01/part2.txt"))
    );
    println!(
        "Part 3: {}",
        part3(include_str!("../../inputs/day01/part3.txt"))
    );
}

fn parse_input(input: &str) -> (Vec<String>, Vec<String>) {
    let mut lines = input.trim().split("\n\n");

    let first = lines
        .next()
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .collect();

    let second = lines
        .next()
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .collect();

    (first, second)
}

fn part1(input: &str) -> String {
    let (names, instructions) = parse_input(input);

    let mut current = 0;
    let size = names.len();

    for instruction in instructions {
        let (d, n) = instruction.split_at(1);
        let steps: i32 = n.parse().unwrap();
        if d == "L" {
            current = (current - steps).max(0)
        } else {
            current = (current + steps).min(size as i32 - 1)
        }
    }

    // your logic
    names.iter().nth(current as usize).unwrap().to_string()
}

fn part2(input: &str) -> String {
    let (names, instructions) = parse_input(input);

    let mut current = 0;
    let size: i32 = names.len() as i32;

    for instruction in instructions {
        let (d, n) = instruction.split_at(1);
        let steps: i32 = n.parse().unwrap();
        if d == "L" {
            current = (current - steps + size) % size
        } else {
            current = (current + steps + size) % size
        }
    }

    // your logic
    names.iter().nth(current as usize).unwrap().to_string()
}

fn part3(input: &str) -> String {
    let (mut names, instructions) = parse_input(input);

    let size = names.len() as i32;

    for instruction in instructions {
        let (d, n) = instruction.split_at(1);
        let steps: i32 = n.parse().unwrap();
        let index = if d == "L" {
            (size - steps % size) % size
        } else {
            steps % size
        };
        names.swap(0, index as usize);
    }

    // your logic
    names[0].clone()
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "Vyrdax,Drakzyph,Fyrryn,Elarzris

        R3,L2,R3,L1";
        assert_eq!(part1(input), "Fyrryn");
    }

    #[test]
    fn test_part2() {
        let input = "Vyrdax,Drakzyph,Fyrryn,Elarzris

        R3,L2,R3,L1";
        assert_eq!(part2(input), "Elarzris");
    }

    #[test]
    fn test_part3() {
        let input = "Vyrdax,Drakzyph,Fyrryn,Elarzris

        R3,L2,R3,L3";
        assert_eq!(part3(input), "Drakzyph");
    }
}
