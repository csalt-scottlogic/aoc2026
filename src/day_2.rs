use anyhow::anyhow;

use crate::helpers::{header, read_one_liner};

pub fn day_2() {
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
        let x = if *a == Waypoint::Red {
            0
        } else {
            6 - u32::from(*a)
        };
        let y = if *b == Waypoint::Red {
            0
        } else {
            6 - u32::from(*b)
        };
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
