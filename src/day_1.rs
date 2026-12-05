use std::collections::HashMap;

use crate::helpers::{header, read_file};

pub fn day_1() {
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
