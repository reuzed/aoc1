// use std::env;
use std::fs;
use std::cmp::min;
use std::cmp::max;

fn mod_100(num: i32) -> i32 {
    (num % 100 + 100) % 100
}

fn main() {
    let contents = fs::read_to_string("input.txt")
    .expect("Should have read file");
    
    let parts = contents.split("\n");

    let mut pos = 50;
    let mut zeroes = 0;

    for part in parts {
        if part.len() == 0{
            continue
        }
        let dir = part.chars().nth(0).unwrap();

        // .expect("Each line contains multiple chars");
        let amount = part[1..].parse::<i32>().unwrap();

        let next_pos = match dir {
            'R' => pos + amount,
            'L' => pos - amount,
            _ => panic!()
        };
        
        // need to count the multiples of 100 between pos and next_pos, not including pos

        let lower = min(pos, next_pos);
        let upper = max(pos, next_pos);

        // n - mod_100(n) maps to largest multiple of 100 at most n
        let clicks = ((upper-mod_100(upper)) - (lower-mod_100(lower)))/100;
        // [-1,1] -> (1-1) - (-1 - 99) -> 100 / 100 = 1
        // [100, 130] -> 0
        // [80, 100] -> 1
        println!("Between {} and {} there are {}. Pos: {}", lower, upper, clicks, pos);
        
        zeroes += clicks;

        if lower % 100 == 0{
            zeroes += 1 // account for the bottom endpoint
        }
        if pos % 100 == 0{
            zeroes -= 1 // if we land on zero, we will double count the zero
        }

        pos = (next_pos % 100 + 100) % 100;

    }
    println!("zeroes {}", zeroes)
}

fn part_one() {
    let contents = fs::read_to_string("input.txt")
    .expect("Should have read file");
    
    let parts = contents.split("\n");

    let mut pos = 50;
    let mut zeroes = 0;

    for part in parts {
        println!("{}", part);
        let dir = match part.chars().nth(0) {
            Some(x) => x,
            None => 'X'
        };
        if dir == 'X' {
            // println!("continuing skipping {}", part);
            continue
        }
        // .expect("Each line contains multiple chars");
        let amount = part[1..].parse::<i32>().unwrap();
        if dir == 'R' {
            pos = pos + amount
        }
        else {
            pos = pos - amount
        }
        pos = (pos % 100 + 100) % 100;

        if pos == 0 {
            zeroes = zeroes + 1
        }
        // println!("pos: {}", pos);

    }
    println!("zeroes {}", zeroes)
}