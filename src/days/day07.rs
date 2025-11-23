use std::{
    collections::{HashMap, HashSet},
    str::Lines,
};

type RuleCollection = HashMap<char, HashSet<char>>;

trait NameMatchTrait {
    fn is_satisfied_by(&self, name: &str) -> bool;
    fn read_rules(&mut self, lines: &mut Lines);
    fn find_possible_words(
        &self,
        name: &mut String,
        words_set: &mut HashSet<String>,
        last_char: &char,
    );
}

impl NameMatchTrait for RuleCollection {
    fn is_satisfied_by(&self, name: &str) -> bool {
        let chars: Vec<char> = name.chars().collect();

        for (i, c) in chars.iter().enumerate() {
            if i == chars.len() - 1 || !self.contains_key(c) {
                continue;
            }
            if !self[c].contains(&chars[i + 1]) {
                return false;
            }
        }

        true
    }

    fn read_rules(&mut self, lines: &mut Lines) {
        for line in lines {
            if line.trim().is_empty() {
                continue;
            }

            let (left, right) = line.split_once('>').unwrap();
            let key = left.trim().chars().next().unwrap();

            let mut values: HashSet<char, _> = HashSet::new();
            for char in right.trim().chars() {
                if char != ',' {
                    values.insert(char);
                }
            }
            self.insert(key, values);
        }
    }

    fn find_possible_words(
        &self,
        name: &mut String,
        words_set: &mut HashSet<String>,
        last_char: &char,
    ) {
        if name.len() >= 11 {
            return;
        }

        let Some(next_chars) = self.get(last_char) else {
            return;
        };
        for nc in next_chars {
            name.push(*nc);
            if words_set.insert(name.clone()) {
                self.find_possible_words(name, words_set, nc);
            }
            name.pop();
        }
    }
}

pub fn run() {
    println!(
        "Part 1: {}",
        part1(include_str!("../../inputs/day07/part1.txt"))
    );
    println!(
        "Part 2: {}",
        part2(include_str!("../../inputs/day07/part2.txt"))
    );
    println!(
        "Part 3: {}",
        part3(include_str!("../../inputs/day07/part3.txt"))
    );
}

fn read_input(input: &str) -> (Vec<String>, RuleCollection) {
    let mut lines = input.trim().lines();
    let names: Vec<String> = lines
        .next()
        .unwrap()
        .split(",")
        .map(|s| s.trim().to_string())
        .collect();

    let mut rules: RuleCollection = HashMap::new();
    rules.read_rules(&mut lines);

    (names, rules)
}

fn part1(input: &str) -> String {
    let (names, rules) = read_input(input);
    names
        .iter()
        .skip_while(|n| !rules.is_satisfied_by(&n))
        .take(1)
        .next()
        .unwrap()
        .to_string()
}

fn part2(input: &str) -> i32 {
    let (names, rules) = read_input(input);
    names
        .iter()
        .enumerate()
        .filter(|(_, name)| rules.is_satisfied_by(name))
        .map(|(idx, _)| idx as i32 + 1)
        .sum()
}

fn part3(input: &str) -> i32 {
    let (names, rules) = read_input(input);
    let valid_names = names.iter().filter(|n| rules.is_satisfied_by(&n));

    let mut words_set: HashSet<String> = HashSet::new();
    for name in valid_names {
        let mut cur = name.clone();
        let last = cur.chars().last().unwrap();
        rules.find_possible_words(&mut cur, &mut words_set, &last);
    }

    words_set.iter().filter(|w| w.len() >= 7).count() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "Oronris,Urakris,Oroneth,Uraketh

r > a,i,o
i > p,w
n > e,r
o > n,m
k > f,r
a > k
U > r
e > t
O > r
t > h";
        assert_eq!(part1(input), "Oroneth");
    }

    #[test]
    fn test_part2() {
        let input = "Xanverax,Khargyth,Nexzeth,Helther,Braerex,Tirgryph,Kharverax

r > v,e,a,g,y
a > e,v,x,r
e > r,x,v,t
h > a,e,v
g > r,y
y > p,t
i > v,r
K > h
v > e
B > r
t > h
N > e
p > h
H > e
l > t
z > e
X > a
n > v
x > z
T > i";
        assert_eq!(part2(input), 23);
    }

    #[test]
    fn test_part3() {
        let input = "Xaryt

X > a,o
a > r,t
r > y,e,a
h > a,e,v
t > h
v > e
y > p,t";
        assert_eq!(part3(input), 25);
        let input = "Khara,Xaryt,Noxer,Kharax

r > v,e,a,g,y
a > e,v,x,r,g
e > r,x,v,t
h > a,e,v
g > r,y
y > p,t
i > v,r
K > h
v > e
B > r
t > h
N > e
p > h
H > e
l > t
z > e
X > a
n > v
x > z
T > i";
        assert_eq!(part3(input), 1154);
    }
}
