use std::cmp::Ordering;

pub fn run() {
    println!(
        "Part 1: {}",
        part1(include_str!("../../inputs/day05/part1.txt")),
    );
    println!(
        "Part 2: {}",
        part2(include_str!("../../inputs/day05/part2.txt")),
    );
    println!(
        "Part 3: {}",
        part3(include_str!("../../inputs/day05/part3.txt")),
    );
}

#[derive(PartialEq, Eq)]
struct SpineSegment {
    center: i32,
    left: Option<i32>,
    right: Option<i32>,
}

impl SpineSegment {
    fn score(&self) -> i32 {
        let nums: Vec<String> = [self.left, Some(self.center), self.right]
            .iter()
            .filter(|x| x.is_some())
            .map(|x| x.unwrap().to_string())
            .collect();
        nums.join("").parse().unwrap()
    }
}

impl Ord for SpineSegment {
    fn cmp(&self, other: &Self) -> Ordering {
        self.score().cmp(&other.score())
    }
}

impl PartialOrd for SpineSegment {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(PartialEq, Eq)]
struct Sword {
    id: i32,
    spines: Vec<SpineSegment>,
}

impl Sword {
    fn quality(&self) -> i64 {
        let centers: Vec<String> = self.spines.iter().map(|s| s.center.to_string()).collect();
        let res = centers.join("");
        res.parse().unwrap()
    }
}

impl Ord for Sword {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.quality().cmp(&other.quality()).then_with(|| {
            let self_spines = &self.spines;
            let other_spines = &other.spines;
            for (s1, s2) in self_spines.iter().zip(other_spines) {
                if s1.cmp(s2) != Ordering::Equal {
                    return s1.cmp(s2);
                }
            }

            Ordering::Equal
        })
    }
}

impl PartialOrd for Sword {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn sword_from_text(sword: &str) -> Sword {
    let (id, nums) = sword.trim().split_once(":").unwrap();
    let id: i32 = id.parse().unwrap();
    let items: Vec<i32> = nums.split(",").map(|i| i.parse().unwrap()).collect();

    let mut spines: Vec<SpineSegment> = Vec::new();
    for item in items {
        let mut found_spine = false;
        for spine in spines.iter_mut() {
            if item < spine.center && spine.left.is_none() {
                spine.left = Some(item);
                found_spine = true;
            } else if item > spine.center && spine.right.is_none() {
                spine.right = Some(item);
                found_spine = true;
            }
            if found_spine {
                break;
            }
        }

        if !found_spine {
            spines.push(SpineSegment {
                center: item,
                left: None,
                right: None,
            });
        }
    }

    Sword { id, spines }
}

fn get_sword_quality(sword: &str) -> i64 {
    sword_from_text(sword).quality()
}

fn part1(input: &str) -> i64 {
    get_sword_quality(input)
}

fn part2(input: &str) -> i64 {
    let qualities: Vec<i64> = input.trim().split("\n").map(get_sword_quality).collect();
    let highest = qualities.iter().max().unwrap();
    let lowest = qualities.iter().min().unwrap();
    highest - lowest
}

fn part3(input: &str) -> i32 {
    let mut swords: Vec<Sword> = input.trim().split("\n").map(sword_from_text).collect();
    swords.sort();
    swords.reverse();
    let mut res = 0;
    for (i, sword) in swords.iter().enumerate() {
        res += (i as i32 + 1) * sword.id;
    }

    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("58:5,3,7,8,9,10,4,5,7,8,8"), 581078);
    }

    #[test]
    fn test_part2() {
        let input = "1:2,4,1,1,8,2,7,9,8,6
2:7,9,9,3,8,3,8,8,6,8
3:4,7,6,9,1,8,3,7,2,2
4:6,4,2,1,7,4,5,5,5,8
5:2,9,3,8,3,9,5,2,1,4
6:2,4,9,6,7,4,1,7,6,8
7:2,3,7,6,2,2,4,1,4,2
8:5,1,5,6,8,3,1,8,3,9
9:5,7,7,3,7,2,3,8,6,7
10:4,1,9,3,8,5,4,3,5,5";
        assert_eq!(part2(input), 77053);
    }

    #[test]
    fn test_part3() {
        let input = "1:7,1,9,1,6,9,8,3,7,2
2:6,1,9,2,9,8,8,4,3,1
3:7,1,9,1,6,9,8,3,8,3
4:6,1,9,2,8,8,8,4,3,1
5:7,1,9,1,6,9,8,3,7,3
6:6,1,9,2,8,8,8,4,3,5
7:3,7,2,2,7,4,4,6,3,1
8:3,7,2,2,7,4,4,6,3,7
9:3,7,2,2,7,4,1,6,3,7";
        assert_eq!(part3(input), 260);
    }
}
