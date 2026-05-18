//https://www.hackerrank.com/challenges/bon-appetit/problem

use std::io;

fn main() {
    let mut input = String::new();
    
    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let mut iter = input.trim().split_whitespace();
    let _n: usize = iter.next().unwrap().parse().unwrap();
    let k: usize = iter.next().unwrap().parse().unwrap();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let bill: Vec<i32> = input
        .trim()
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let b: i32 = input.trim().parse().unwrap();

    let total: i32 = bill.iter().enumerate()
        .filter(|&(i, _)| i != k)
        .map(|(_, &x)| x)
        .sum();

    let anna_share = total / 2;

    if anna_share == b {
        println!("Bon Appetit");
    } else {
        println!("{}", b - anna_share);
    }
}