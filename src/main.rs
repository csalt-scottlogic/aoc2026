use anyhow::anyhow;
use std::{collections::HashMap, fs, path::Path};

fn main() {
    day_1();
    day_2();
    day_3();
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

fn day_3() {
    header(3);
    day_3_part_1();
    day_3_part_2();
}

fn day_3_part_1() {
    let input = read_file("day3/input.txt");
    let input_map = collect_map(&input);
    let mut count = 0;
    for row in 0..(input_map.len() - 1) {
        let check_spots = trees_in_row(&input_map[row]);
        if check_spots.is_empty() {
            continue;
        }
        for spot_check_left in 0..(check_spots.len() - 1) {
            for spot_check_right in (spot_check_left + 1)..check_spots.len() {
                let top_left = MapCoords {
                    col: check_spots[spot_check_left],
                    row
                };
                let top_right = MapCoords {
                    col: check_spots[spot_check_right],
                    row
                };
                
                if is_square(&input_map, &top_left, &top_right) {
                    count += 1;
                }
            }
        }
    }

    println!("{count}");
}

fn day_3_part_2() {
    let input = read_file("day3/input.txt");
    let input_map = collect_map(&input);
    let mut count = 0;
    for row in 0..(input_map.len() - 1) {
        let check_spots = trees_in_row(&input_map[row]);
        if check_spots.is_empty() {
            continue;
        }
        for spot in check_spots {
            let spot_coord = MapCoords {
                row,
                col: spot
            };
            let potential_squares = trees_in_triangle(&input_map, &spot_coord);
            for other_corner in potential_squares {
                if is_rot_square(&input_map, &spot_coord, &other_corner) {
                    count += 1;
                }
            }
        }
    }

    println!("{count}");
}

fn collect_map(map: &[String]) -> Vec<Vec<MapSquare>> {
    map.iter().map(|x| collect_map_line(x)).collect()
}

fn collect_map_line(line: &str) -> Vec<MapSquare> {
    line.chars().filter_map(|c| MapSquare::try_from(c).ok()).collect()
}

fn is_square(map: &[Vec<MapSquare>], top_left: &MapCoords, top_right: &MapCoords) -> bool {
    let map_height = map.len();
    let side = top_right.col - top_left.col;
    let bottom_row = top_left.row + side;
    bottom_row < map_height && map[bottom_row][top_left.col] == MapSquare::Tree 
        && map[bottom_row][top_right.col] == MapSquare::Tree
}

fn is_rot_square(map: &[Vec<MapSquare>], top_left: &MapCoords, top_right: &MapCoords) -> bool {
    let row_stride = top_right.row - top_left.row;
    let col_stride = top_right.col - top_left.col;
    if row_stride > top_left.col {
        return false;
    }
    if top_right.row + col_stride >= map.len() {
        return false;
    }
    map[top_left.row + col_stride][top_left.col - row_stride] == MapSquare::Tree &&
        map[top_right.row + col_stride][top_right.col - row_stride] == MapSquare::Tree
}

fn trees_in_row(map_row: &[MapSquare]) -> Vec<usize> {
    map_row.iter().enumerate().filter_map(|x| {
        if *x.1 == MapSquare::Tree {
            Some(x.0)
        } else {
            None
        }
    }).collect()
}

fn trees_in_triangle(map: &[Vec<MapSquare>], spot: &MapCoords) -> Vec<MapCoords> {
    let mut results: Vec<MapCoords> = vec![];
    let map_width = map[0].len();
    for row in spot.row..map.len() {
        for col in (spot.col + 1)..map_width {
            if row == spot.row && col == spot.col {
                continue;
            }
            if map[row][col] == MapSquare::Tree {
                results.push(MapCoords { row, col })
            }
        }
    }
    results
}

#[derive(Copy, Clone, Debug)]
struct MapCoords {
    row: usize,
    col: usize,
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum MapSquare {
    Ground,
    Tree
}

impl TryFrom<char> for MapSquare {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Self::Ground),
            '#' => Ok(Self::Tree),
            _ => Err(anyhow!("invalid map square"))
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
