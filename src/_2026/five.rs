use ahash::{HashSet, HashSetExt};

trait Runnable {
    fn run(&self, number: u32) -> u32;
}

struct OctButton {}
impl Runnable for OctButton {
    fn run(&self, number: u32) -> u32 {
        let mut oct = 0;
        let mut place = 1;
        let mut decimal = number;
        while decimal > 0 {
            oct += (decimal % 8) * place;
            place *= 10;
            decimal /= 8;
        }
        oct
    }
}

struct BkspButton {}
impl Runnable for BkspButton {
    fn run(&self, number: u32) -> u32 {
        number / 10
    }
}

struct ReplaceButton {
    find: u32,
    replace: u32,
}
impl Runnable for ReplaceButton {
    fn run(&self, number: u32) -> u32 {
        let mut replaced = 0;
        let mut place = 1;
        let mut decimal = number;
        // loop at least once, so 0 counts as the digit "0"
        loop {
            let digit = decimal % 10;
            let new_digit = if digit == self.find { self.replace } else { digit };
            replaced += new_digit * place;
            place *= 10;
            decimal /= 10;
            if decimal == 0 {
                break;
            }
        }
        replaced
    }
}

struct AddButton {
    number: u32,
    factor: u32,
}
impl Runnable for AddButton {
    fn run(&self, number: u32) -> u32 {
        number * self.factor + self.number
    }
}
struct MultiplicationButton {
    number: u32,
}
impl Runnable for MultiplicationButton {
    fn run(&self, number: u32) -> u32 {
        number * self.number
    }
}
struct DivisionButton {
    number: u32,
}
impl Runnable for DivisionButton {
    fn run(&self, number: u32) -> u32 {
        number / self.number
    }
}

fn parse_buttons(input: &str, buttons: &mut Vec<Box<dyn Runnable>>) {
    for button in input.trim().split(' ') {
        let inner = &button[1..button.len() - 1]; // strip the [ ]
        let parsed: Box<dyn Runnable> = if inner == "oct" {
            Box::new(OctButton {})
        } else if inner == "bksp" {
            Box::new(BkspButton {})
        } else if let Some((find, replace)) = inner.split_once("->") {
            Box::new(ReplaceButton { find: find.parse().unwrap(), replace: replace.parse().unwrap() })
        } else if let Some(n) = inner.strip_prefix('*') {
            Box::new(MultiplicationButton { number: n.parse().unwrap() })
        } else if let Some(n) = inner.strip_prefix('/') {
            Box::new(DivisionButton { number: n.parse().unwrap() })
        } else {
            Box::new(AddButton { number: inner.parse().unwrap(), factor: 10u32.pow(inner.len() as u32) })
        };
        buttons.push(parsed);
    }
}

pub fn part_1(input: &[u8]) -> i64 {
    let input = std::str::from_utf8(input).unwrap();
    let mut buttons: Vec<Box<dyn Runnable>> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::new();
    let mut previous: Vec<u32> = vec![0];
    let mut sum: u32 = 0;
    parse_buttons(input, &mut buttons);

    for _ in 0..3 {
        let mut next: Vec<u32> = vec![];
        for num in previous.iter() {
            for button in buttons.iter() {
                let new_num = button.run(*num);
                if !seen.contains(&new_num) {
                    seen.insert(new_num);
                    sum += new_num as u32;
                    next.push(new_num);
                }
            }
        }
        previous = next;
    }

    sum as i64
}

pub fn part_2(input: &[u8]) -> i64 {
    let input = std::str::from_utf8(input).unwrap();
    let mut buttons: Vec<Box<dyn Runnable>> = Vec::new();
    let mut seen: [u8; 10000] = [0; 10000];
    let mut previous: Vec<u32> = vec![0];
    seen[0] = 1;
    let mut sum: u32 = 0;
    parse_buttons(input, &mut buttons);

    while previous.len() > 0 {
        let mut next: Vec<u32> = vec![];
        for num in previous.iter() {
            for button in buttons.iter() {
                let new_num = button.run(*num);
                if new_num <= 9999 && seen[new_num as usize] == 0 {
                    seen[new_num as usize] = 1;
                    sum += new_num as u32;
                    next.push(new_num);
                }
            }
        }
        previous = next;
    }

    sum as i64
}
