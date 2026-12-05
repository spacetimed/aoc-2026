use std::collections::HashMap;

fn main() {

    let input_lines = include_str!("input.txt").lines();
    let mut line_counts = HashMap::new();

    for num in input_lines {
        let count = line_counts.entry(num).or_insert(0);
        *count += 1;
    }

    let mut pairs: Vec<_> = line_counts.iter().collect();
    pairs.sort_unstable_by_key(|pair| pair.1);
    pairs.reverse();
    
    // print top 3
    for pair in pairs.iter().take(3) {
        println!("{:?}", pair)
    }

    // multiply top 3
    let res_top: i64 = pairs.iter()
        .take(3)
        .map(|pair| pair.0.parse::<i64>().unwrap())
        .product();

    println!("part 1: {res_top}");

    // print bottom 3
    for pair in pairs.iter().rev().take(3) {
        println!("{:?}", pair)
    }

    // multiply bottom 3
    let res_bottom: i64 = pairs.iter()
        .rev()
        .take(3)
        .map(|pair| pair.0.parse::<i64>().unwrap())
        .product();

    println!("part 2: {res_bottom}");

}