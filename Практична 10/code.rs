//https://www.hackerrank.com/challenges/sock-merchant/problem

use std::collections::HashMap;

fn sock_merchant(ar: &[i32]) -> i32 {
    let mut count = HashMap::new();
    
    for &color in ar {
        *count.entry(color).or_insert(0) += 1;
    }
    
    let mut pairs = 0;
    for &freq in count.values() {
        pairs += freq / 2;
    }
    
    pairs
}

fn main() {
    use std::io;

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.clear();

    io::stdin().read_line(&mut input).unwrap();
    let ar: Vec<i32> = input.trim().split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    let result = sock_merchant(&ar);
    println!("{}", result);
}