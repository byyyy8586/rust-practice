//https://www.hackerrank.com/challenges/birthday-cake-candles/problem

use std::io;

fn birthday_cake_candles(candles: &[i32]) -> i32 {
    let mut max_height = 0;
    let mut count = 0;

    for &height in candles {
        if height > max_height {
            max_height = height;
            count = 1;
        } else if height == max_height {
            count += 1;
        }
    }
    count
}

fn main() {
    let mut input = String::new();
    
    io::stdin().read_line(&mut input).unwrap();
    let _n: usize = input.trim().parse().unwrap();
    input.clear();

    io::stdin().read_line(&mut input).unwrap();
    let candles: Vec<i32> = input
        .trim()
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    let result = birthday_cake_candles(&candles);
    println!("{}", result);
}