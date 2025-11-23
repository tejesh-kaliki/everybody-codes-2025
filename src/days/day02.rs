pub fn run() {
    let z = part1(include_str!("../../inputs/day02/part1.txt"));
    println!("Part 1: [{},{}]", z.x, z.y);
    println!(
        "Part 2: {}",
        part2(include_str!("../../inputs/day02/part2.txt"))
    );
    println!(
        "Part 3: {}",
        part3(include_str!("../../inputs/day02/part3.txt"))
    );
}

#[derive(Copy, Clone, Debug, PartialEq)]
struct Complex {
    x: i64,
    y: i64,
}

impl Complex {
    fn square(self) -> Complex {
        Complex {
            x: self.x * self.x - self.y * self.y,
            y: 2 * self.x * self.y,
        }
    }

    fn div(self, k: i64) -> Complex {
        Complex {
            x: self.x / k,
            y: self.y / k,
        }
    }

    fn add(self, other: Complex) -> Complex {
        Complex {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    fn is_in_range(self) -> bool {
        (-1_000_000..=1_000_000).contains(&self.x) && (-1_000_000..=1_000_000).contains(&self.y)
    }

    fn should_engrave(self) -> bool {
        let mut rz = Complex { x: 0, y: 0 };
        for _ in 0..100 {
            rz = rz.square().div(100_000).add(self);
            if !rz.is_in_range() {
                return false;
            }
        }

        true
    }
}

fn parse_input(input: &str) -> Complex {
    let mut values = input
        .trim()
        .split_once('[')
        .unwrap()
        .1
        .split_once(']')
        .unwrap()
        .0
        .split(',');

    let x: i64 = values.next().unwrap().trim().parse().unwrap();
    let y: i64 = values.next().unwrap().trim().parse().unwrap();
    Complex { x: x, y: y }
}

fn part1(input: &str) -> Complex {
    let z = parse_input(input);
    let mut rz = Complex { x: 0, y: 0 };

    for _ in 0..3 {
        rz = rz.square().div(10).add(z);
    }

    println!("{}, {}", rz.x, rz.y);
    rz
}

fn part2(input: &str) -> i32 {
    let z = parse_input(input);

    let mut n = 0;
    for j in 0..=100 {
        for i in 0..=100 {
            if z.add(Complex {
                x: i * 10,
                y: j * 10,
            })
            .should_engrave()
            {
                n += 1;
            }
        }
    }

    n
}

fn part3(input: &str) -> i32 {
    let z = parse_input(input);
    let mut n = 0;
    for j in 0..=1000 {
        for i in 0..=1000 {
            if z.add(Complex { x: i, y: j }).should_engrave() {
                n += 1;
            }
        }
    }

    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "A=[25,9]";
        assert_eq!(part1(input), Complex { x: 357, y: 862 });
    }

    #[test]
    fn test_part2() {
        let input = "A=[35300,-64910]";
        assert_eq!(part2(input), 4076);
    }

    #[test]
    fn test_part3() {
        let input = "A=[35300,-64910]";
        assert_eq!(part3(input), 406954);
    }
}
