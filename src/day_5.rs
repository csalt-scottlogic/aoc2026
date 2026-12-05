use std::{
    collections::{HashSet, VecDeque},
    str::FromStr,
};

use anyhow::anyhow;
use regex::{Captures, Regex};

use crate::helpers::{header, read_one_liner};

pub fn day_5() {
    header(5);
    day_5_part_1();
    day_5_part_2();
}

const OVERFLOW_ABOVE: u32 = 9999;

fn day_5_part_1() {
    day_5_impl(Some(3));
}

fn day_5_part_2() {
    day_5_impl(None);
}

fn day_5_impl(max_depth: Option<usize>) {
    let buttons = capture_input();
    let mut results = HashSet::<u32>::new();
    enumerate_sequences(&buttons, &mut results, max_depth);
    println!("{}", sum_map(&results));
}

fn sum_map(map: &HashSet<u32>) -> u32 {
    map.iter().sum()
}

fn capture_input() -> Vec<Button> {
    read_one_liner("day5/input.txt")
        .split(" ")
        .filter_map(|x| Button::from_str(x).ok())
        .collect()
}

fn is_useful(
    sum: u32,
    button: &Button,
    reachable_results: &HashSet<u32>,
    use_existing_results: bool,
) -> bool {
    let test = button.process(sum);
    sum != test
        && test <= OVERFLOW_ABOVE
        && (!use_existing_results || !reachable_results.contains(&test))
}

fn enumerate_sequences(
    button_table: &[Button],
    reachable_results: &mut HashSet<u32>,
    max_length: Option<usize>,
) {
    let mut to_process = VecDeque::<Vec<u16>>::new();
    to_process.push_back(vec![]);
    while !to_process.is_empty() {
        let sequence = to_process.pop_front().unwrap();
        let result = Button::process_seq(&sequence, button_table);
        reachable_results.insert(result);
        if let Some(max_len) = max_length {
            if sequence.len() >= max_len {
                continue;
            }
        }

        for b in button_table.iter().enumerate() {
            if is_useful(result, b.1, reachable_results, max_length.is_none()) {
                let mut new_seq = sequence.to_vec();
                new_seq.push(b.0 as u16);
                to_process.push_back(new_seq);
            }
        }
    }
}

#[derive(Debug, Copy, Clone)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Button {
    fn process(&self, input: u32) -> u32 {
        match self {
            Self::Append(x) => input * 10 + x,
            Self::Multiply(x) => input * x,
            Self::Divide(x) => input / x,
            Self::Replace(x, y) => {
                let stringrep = format!("{input}");
                let strx = format!("{x}");
                let stry = format!("{y}");
                let result = str::replace(&stringrep, &strx, &stry);
                result.parse::<u32>().unwrap_or_default()
            }
            Self::Octal => {
                let stringrep = format!("{input:o}");
                stringrep.parse::<u32>().unwrap_or_default()
            }
            Self::Backspace => input / 10,
        }
    }

    fn process_seq(seq: &[u16], table: &[Button]) -> u32 {
        let mut sum = 0;
        for b in seq {
            sum = table[*b as usize].process(sum);
        }
        sum
    }
}

impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "[oct]" {
            return Ok(Self::Octal);
        }
        if s == "[bksp]" {
            return Ok(Self::Backspace);
        }
        let append_pattern = Regex::new(r"\[(\d)\]").unwrap();
        if let Some(captures) = append_pattern.captures(s) {
            return Ok(Self::Append(safe_capture(&captures, 1)));
        }
        let multiply_pattern = Regex::new(r"\[\*(\d)\]").unwrap();
        if let Some(captures) = multiply_pattern.captures(s) {
            return Ok(Self::Multiply(safe_capture(&captures, 1)));
        }
        let divide_pattern = Regex::new(r"\[/(\d)\]").unwrap();
        if let Some(captures) = divide_pattern.captures(s) {
            return Ok(Self::Divide(safe_capture(&captures, 1)));
        }
        let replace_pattern = Regex::new(r"\[(\d)->(\d)\]").unwrap();
        if let Some(captures) = replace_pattern.captures(s) {
            return Ok(Self::Replace(
                safe_capture(&captures, 1),
                safe_capture(&captures, 2),
            ));
        }
        Err(anyhow!("unknown button"))
    }
}

fn safe_capture(cap: &Captures<'_>, i: usize) -> u32 {
    cap.get(i).unwrap().as_str().parse().unwrap_or_default()
}
