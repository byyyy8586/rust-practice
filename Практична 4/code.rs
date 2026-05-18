//https://www.hackerrank.com/challenges/grading/problem

fn grading_students(grades: &[i32]) -> Vec<i32> {
    grades
        .iter()
        .map(|&g| {
            if g < 38 {
                g
            } else {
                let next_multiple = ((g / 5) + 1) * 5;
                if next_multiple - g < 3 {
                    next_multiple
                } else {
                    g
                }
            }
        })
        .collect()
}

fn main() {
    use std::io;

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();

    let mut grades = Vec::with_capacity(n);
    for _ in 0..n {
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        let grade: i32 = input.trim().parse().unwrap();
        grades.push(grade);
    }

    let result = grading_students(&grades);

    for grade in result {
        println!("{}", grade);
    }
}