use anyhow::anyhow;

use crate::helpers::{header, read_file};

pub fn day_3() {
    header(3);
    day_3_impl(false);
    day_3_impl(true);
}

fn day_3_impl(is_part_2: bool) {
    let input = read_file("day3/input.txt");
    let input_map = collect_map(&input);
    let mut count = 0;
    for row in 0..(input_map.len() - 1) {
        let check_spots = trees_in_row(&input_map[row]);
        if check_spots.is_empty() {
            continue;
        }
        if !is_part_2 {
            count += spot_check_part_1(&input_map, row, &check_spots);
        } else {
            count += spot_check_part_2(&input_map, row, &check_spots);
        }
    }

    println!("{count}");
}

fn spot_check_part_1(map: &[Vec<MapSquare>], row: usize, check_spots: &[usize]) -> i32 {
    let mut count = 0;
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
                
                if is_square(map, &top_left, &top_right) {
                    count += 1;
                }
            }
        }
    count
}

fn spot_check_part_2(map: &[Vec<MapSquare>], row: usize, check_spots: &[usize]) -> i32 {
    let mut count = 0;
    for spot in check_spots {
            let spot_coord = MapCoords {
                row,
                col: *spot
            };
            let potential_squares = trees_in_triangle(map, &spot_coord);
            for other_corner in potential_squares {
                if is_rot_square(map, &spot_coord, &other_corner) {
                    count += 1;
                }
            }
        }
    count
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
