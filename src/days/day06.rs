pub fn run() {
    println!(
        "Part 1: {}",
        part1(include_str!("../../inputs/day06/part1.txt")),
    );
    println!(
        "Part 2: {}",
        part2(include_str!("../../inputs/day06/part2.txt")),
    );
    println!(
        "Part 3: {}",
        part3(include_str!("../../inputs/day06/part3.txt"), 1000, 1000),
    );
}

fn part1(input: &str) -> i32 {
    let mut total = 0;
    let mut trainers = 0;

    for char in input.chars() {
        match char {
            'A' => trainers += 1,
            'a' => total += trainers,
            _ => (),
        };
    }

    total
}

fn part2(input: &str) -> i32 {
    let mut total = 0;
    let mut trainers = (0, 0, 0);

    for char in input.chars() {
        match char {
            'A' => trainers.0 += 1,
            'a' => total += trainers.0,
            'B' => trainers.1 += 1,
            'b' => total += trainers.1,
            'C' => trainers.2 += 1,
            'c' => total += trainers.2,
            _ => (),
        };
    }

    total
}

fn get_char_at(chars: &Vec<char>, index: i32, repeat: i32) -> Option<char> {
    if index < 0 || index >= chars.len() as i32 * repeat {
        None
    } else {
        Some(chars[(index % chars.len() as i32) as usize])
    }
}

fn part3(input: &str, repeat: i32, range: i32) -> i64 {
    let chars: Vec<char> = input.trim().chars().collect();
    let mut total = 0;

    let mut trainers = (0, 0, 0);
    for i in 0..range {
        match get_char_at(&chars, i, repeat) {
            Some('A') => trainers.0 += 1,
            Some('B') => trainers.1 += 1,
            Some('C') => trainers.2 += 1,
            _ => (),
        }
    }

    let total_chars = chars.len() as i32 * repeat;
    for i in 0..total_chars {
        match get_char_at(&chars, i - range - 1, repeat) {
            Some('A') => trainers.0 -= 1,
            Some('B') => trainers.1 -= 1,
            Some('C') => trainers.2 -= 1,
            _ => (),
        }

        match get_char_at(&chars, i + range, repeat) {
            Some('A') => trainers.0 += 1,
            Some('B') => trainers.1 += 1,
            Some('C') => trainers.2 += 1,
            _ => (),
        }

        match get_char_at(&chars, i, repeat) {
            Some('a') => total += trainers.0,
            Some('b') => total += trainers.1,
            Some('c') => total += trainers.2,
            _ => (),
        }
    }

    total
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("ABabACacBCbca"), 5);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("ABabACacBCbca"), 11)
    }

    #[test]
    fn test_part3() {
        assert_eq!(part3("AABCBABCABCabcabcABCCBAACBCa", 1, 10), 34);
        assert_eq!(part3("AABCBABCABCabcabcABCCBAACBCa", 2, 10), 72);
        assert_eq!(part3("AABCBABCABCabcabcABCCBAACBCa", 1000, 1000), 3_442_321);
    }
}
