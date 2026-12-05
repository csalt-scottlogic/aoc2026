use std::{fs, path::Path};

pub fn header(day: u32) {
    println!(
        "\nDay {day}\n{}",
        if day >= 10 { "------" } else { "-----" }
    );
}

pub fn read_file(fnbase: &str) -> Vec<String> {
    let fpath = Path::new("src").join(fnbase);
    fs::read_to_string(&fpath)
        .unwrap()
        .lines()
        .map(|x| x.to_string())
        .collect()
}

pub fn read_one_liner(fnbase: &str) -> String {
    let fpath = Path::new("src").join(fnbase);
    fs::read_to_string(&fpath).unwrap()
}
