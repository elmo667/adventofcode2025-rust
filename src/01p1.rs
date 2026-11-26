use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    let mut i: u64 = 50;
    let mut result: u64 = 0;
    if let Ok(lines) = read_lines("./input") {
        for line in lines.map_while(Result::ok) {
            if line.bytes().nth(0).unwrap() == 82 { // R 
            i = (i + line[1..].parse::<u64>().unwrap() ) % 100;
            }
        else {
            i = (1000 + i - line[1..].parse::<u64>().unwrap() ) % 100;
            }
        println!("i is {}", i);
        if i == 0 {
            result += 1;
        }
        }
    }
println!("{}", result);
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

fn first_byte(s: &str) -> Option<&u8> {
    return s.as_bytes().get(0);
}

fn other_bytes(s: &str) -> Option<&[u8]> {
    return s.as_bytes().get(1..);
}