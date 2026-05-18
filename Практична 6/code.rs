//https://www.hackerrank.com/challenges/kangaroo/problem

fn kangaroo(x1: i32, v1: i32, x2: i32, v2: i32) -> String {
    if v1 == v2 {
        return if x1 == x2 { "YES".to_string() } else { "NO".to_string() };
    }

    if (x2 - x1) % (v1 - v2) == 0 && (x2 - x1) / (v1 - v2) >= 0 {
        "YES".to_string()
    } else {
        "NO".to_string()
    }
}

fn main() {
    use std::io;

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    
    let mut numbers = input.trim().split_whitespace();
    let x1: i32 = numbers.next().unwrap().parse().unwrap();
    let v1: i32 = numbers.next().unwrap().parse().unwrap();
    let x2: i32 = numbers.next().unwrap().parse().unwrap();
    let v2: i32 = numbers.next().unwrap().parse().unwrap();

    let result = kangaroo(x1, v1, x2, v2);
    println!("{}", result);
}