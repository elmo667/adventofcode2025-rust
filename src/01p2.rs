use std::fs::File;
use std::io::{self, BufRead, Write};
use std::path::Path;

fn main() {
    let mut i: u64 = 50;
    let mut result: u64 = 0;
    if let Ok(lines) = read_lines("./input") {
        for line in lines.map_while(Result::ok) {
            if line.bytes().nth(0).unwrap() == 82 { // R 
            let mut j: u64 = line[1..].parse::<u64>().unwrap();
            print!{"{}",result};
            io::stdout().flush();
            result = result + (j / 100);
            println!(" + {} = {}",(j/100),result);
            println!("{} + {}",i,j);
            j = j % 100;
            i =  i + j;
            if i >= 100 {result+=1;i-=100}
            }
        else {
            let mut j: u64 = line[1..].parse::<u64>().unwrap();
            if i !=0 {result = result + (j / 100);}
            else {result = result + (j / 100) -1;}
            println!("{} - {}",i,j);
            j = j % 100;
            i = 100 + i - j;
            if i <= 100  {result+=1}
            i = i % 100;
            }
        println!("i is {}", i);

        }
    }
println!("{}", result);
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}