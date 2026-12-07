use std::collections::HashMap;

fn main() {
    let data = input_data();
    println!("{}", solve1(&data));
    println!("{}", solve2(&data));
}

fn input_data() -> Vec<i64> {
    let mut data = Vec::new();
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        let value: i64 = line.parse().unwrap();
        data.push(value);
    }
    data
}

fn solve1(data: &[i64]) -> i64 {
    let mut count: HashMap<i64, usize> = HashMap::new();
    for &value in data {
        *count.entry(value).or_insert(0) += 1;
    }
    let mut count: Vec<_> = count.into_iter().collect();

    count.sort_by(|a, b| b.1.cmp(&a.1));
    count.iter().take(3).map(|(value, _)| *value).product()
}

fn solve2(data: &[i64]) -> i64 {
    let mut count: HashMap<i64, usize> = HashMap::new();
    for &value in data {
        *count.entry(value).or_insert(0) += 1;
    }
    let mut count: Vec<_> = count.into_iter().collect();

    count.sort_by(|a, b| a.1.cmp(&b.1));
    count.iter().take(3).map(|(value, _)| *value).product()
}
