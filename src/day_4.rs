use std::fmt::Display;

use anyhow::anyhow;

use crate::helpers::{header, read_file, read_one_liner};

pub fn day_4() {
    header(4);
    day_4_part_1();
    day_4_part_2();
}

fn day_4_part_1() {
    let input = collect_barcodes();
    let mut sum = 0;
    for code in input {
        sum += process_code(&code);
    }
    println!("{sum}");
}

fn day_4_part_2() {
    let input = collect_ginormous_barcode();
    let sum = process_code(&input);
    println!("{sum}");
}

fn process_code(code: &[BarcodeColour]) -> usize {
    if code
        .iter()
        .filter(|c| **c != BarcodeColour::Unknown)
        .count()
        < 2
    {
        1
    } else {
        for cadence in 1..code.len() {
            if cadence_check(code, cadence) {
                return cadence;
            }
        }
        code.len()
    }
}

fn cadence_check(code: &[BarcodeColour], cadence: usize) -> bool {
    for x in 0..=cadence {
        let mut idx = x;
        let mut comparator = code[idx];
        idx += cadence;
        while idx < code.len() {
            if !BarcodeColour::fuzzy_eq(&comparator, &code[idx]) {
                return false;
            }
            if comparator == BarcodeColour::Unknown && code[idx] != BarcodeColour::Unknown {
                comparator = code[idx];
            }
            idx += cadence;
        }
    }
    true
}

fn collect_barcodes() -> Vec<Vec<BarcodeColour>> {
    let input = read_file("day4/input.txt");
    input.iter().map(|c| collect_barcode(c)).collect()
}

fn collect_ginormous_barcode() -> Vec<BarcodeColour> {
    let input = read_one_liner("day4/input.txt");
    let one_liner: String = input.chars().filter(|c| *c != '\n').collect();
    collect_barcode(&one_liner)
}

fn collect_barcode(code: &str) -> Vec<BarcodeColour> {
    code.chars()
        .filter_map(|c| BarcodeColour::try_from(c).ok())
        .collect()
}

fn _fmt_barcode(code: &[BarcodeColour]) -> String {
    let mut output = String::new();
    for c in code {
        output += &c.to_string();
    }
    output
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
enum BarcodeColour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl BarcodeColour {
    fn fuzzy_eq(a: &BarcodeColour, b: &BarcodeColour) -> bool {
        *a == BarcodeColour::Unknown || *b == BarcodeColour::Unknown || *a == *b
    }
}

impl TryFrom<char> for BarcodeColour {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(BarcodeColour::Red),
            'o' => Ok(BarcodeColour::Orange),
            'y' => Ok(BarcodeColour::Yellow),
            'g' => Ok(BarcodeColour::Green),
            'b' => Ok(BarcodeColour::Blue),
            'v' => Ok(BarcodeColour::Violet),
            '?' => Ok(BarcodeColour::Unknown),
            _ => Err(anyhow!("invalid barcode")),
        }
    }
}

impl Display for BarcodeColour {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            BarcodeColour::Red => 'r',
            BarcodeColour::Orange => 'o',
            BarcodeColour::Yellow => 'y',
            BarcodeColour::Green => 'g',
            BarcodeColour::Blue => 'b',
            BarcodeColour::Violet => 'v',
            BarcodeColour::Unknown => '?',
        };
        write!(f, "{c}")
    }
}

#[cfg(test)]
mod tests {
    use crate::day_4::{cadence_check, collect_barcode};

    #[test]
    fn counterexample_1() {
        let code = collect_barcode("?gob");

        let test_output = cadence_check(&code, 3);

        assert!(test_output);
    }
}
