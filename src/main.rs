use anyhow::anyhow;
use std::{collections::HashMap, fs, path::Path};

fn main() {
    day_1();
    day_2();
}

fn day_1() {
    header(1);
    day_1_part_1();
    day_1_part_2();
}

fn day_1_part_1() {
    day_1_impl(true)
}

fn day_1_part_2() {
    day_1_impl(false)
}

fn day_1_impl(is_part_1: bool) {
    let input: Vec<_> = read_file("day1/input.txt")
        .iter()
        .map(|x| x.parse::<u32>().unwrap())
        .collect();
    let mut map = HashMap::<u32, u32>::new();
    for x in input {
        if let Some(y) = map.get_mut(&x) {
            *y += 1;
        } else {
            map.insert(x, 1);
        }
    }
    let mut map_entries: Vec<_> = map.into_iter().collect();
    map_entries.sort_by_key(|x| x.1);
    if is_part_1 {
        map_entries.reverse();
    }
    let output = map_entries[0].0 * map_entries[1].0 * map_entries[2].0;

    println!("{output}");
}

fn day_2() {
    header(2);
    day_2_part_1();
    day_2_part_2();
}

fn day_2_part_1() {
    let program = collect_program("day2/input.txt");
    let sum = sum_distance(&program);

    println!("{sum}");
}

fn day_2_part_2() {
    let mut program = collect_program("day2/input.txt");
    program.sort_by(|a, b| {
        let x = if *a == Waypoint::Red { 0 } else { 6 - u32::from(*a) };
        let y = if *b == Waypoint::Red { 0 } else { 6 - u32::from(*b) };
        x.cmp(&y)
    });
    let sum = sum_distance(&program);

    println!("{sum}");
}

fn collect_program(fnbase: &str) -> Vec<Waypoint> {
    let input = read_one_liner(fnbase);
    input
        .chars()
        .filter_map(|x| Waypoint::try_from(x).ok())
        .collect()
}

fn sum_distance(program: &[Waypoint]) -> u32 {
    let mut sum = 0;
    let mut current_waypoint = Waypoint::Red;
    for instr in program {
        let c = u32::from(current_waypoint);
        let n = u32::from(*instr);
        sum += if n > c { n - c } else { 6 + n - c };
        current_waypoint = *instr;
    }

    sum
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoint {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            _ => Err(anyhow!("invalid waypoint")),
        }
    }
}

impl From<Waypoint> for u32 {
    fn from(value: Waypoint) -> Self {
        match value {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5,
        }
    }
}

fn header(day: u32) {
    println!("Day {day}\n{}", if day >= 10 { "------" } else { "-----" });
}

fn read_file(fnbase: &str) -> Vec<String> {
    let fpath = Path::new("src").join(fnbase);
    fs::read_to_string(&fpath)
        .unwrap()
        .lines()
        .map(|x| x.to_string())
        .collect()
}

fn read_one_liner(fnbase: &str) -> String {
    let fpath = Path::new("src").join(fnbase);
    fs::read_to_string(&fpath).unwrap()
}
