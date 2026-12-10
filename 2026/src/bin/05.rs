use std::collections::HashSet;
use std::io::Read;
use std::sync::OnceLock;

#[derive(Debug, Clone)]
enum Key {
    Number(i64),
    Mult(i64),
    Div(i64),
    Replace((i64, i64)),
    Oct,
    BackSpace,
}

fn main() {
    let data = input_data();
    register_keys(&data);
    println!("{}", solve1());
    println!("{}", solve2());
}

fn input_data() -> Vec<Key> {
    let mut buffer = String::new();
    std::io::stdin()
        .read_to_string(&mut buffer)
        .expect("Fail to read STDIN");
    buffer.split_whitespace().map(parse_key).collect()
}

fn parse_key(s: &str) -> Key {
    let s = s.trim();
    let s = &s[1..(s.len() - 1)];
    if s == "oct" {
        return Key::Oct;
    }
    if s == "bksp" {
        return Key::BackSpace;
    }
    if let Some(a) = s.strip_prefix('/') {
        return Key::Div(a.parse().unwrap());
    }
    if let Some(a) = s.strip_prefix('*') {
        return Key::Mult(a.parse().unwrap());
    }
    if let Some((a, b)) = s.split_once("->") {
        return Key::Replace((a.parse().unwrap(), b.parse().unwrap()));
    }
    Key::Number(s.parse().unwrap())
}

static KEYS: OnceLock<Vec<Key>> = OnceLock::new();

fn register_keys(data: &Vec<Key>) {
    KEYS.set(data.clone()).unwrap();
    eprintln!("KEYS: {:?}", &KEYS.get().unwrap());
}

fn next(value: i64) -> HashSet<i64> {
    let mut new_values = HashSet::new();
    for key in KEYS.get().unwrap().iter() {
        let new_value = match key {
            Key::Number(x) => value * 10 + *x,
            Key::Mult(x) => value * x,
            Key::Div(x) => value / x,
            Key::Replace((a, b)) => {
                if value == 0 && a == &0 {
                    *b
                } else {
                    let mut x = value;
                    let mut nv = 0;
                    let mut base = 1;
                    while x > 0 {
                        let mut d = x % 10;
                        if d == *a {
                            d = *b;
                        }

                        nv += d * base;
                        x /= 10;
                        base *= 10;
                    }
                    nv
                }
            }
            Key::Oct => {
                let mut nv = 0;
                let mut base = 1;
                let mut x = value;
                while x > 0 {
                    let d = x % 8;
                    x /= 8;
                    nv += d * base;
                    base *= 10;
                }
                nv
            }
            Key::BackSpace => value / 10,
        };
        new_values.insert(new_value);
    }
    new_values
}

fn solve1() -> i64 {
    let mut values: HashSet<i64> = HashSet::new();
    let mut prev_values: HashSet<i64> = HashSet::from([0]);
    for _ in 0..3 {
        let mut new_values: HashSet<i64> = HashSet::new();
        for value in prev_values.iter() {
            new_values.extend(next(*value));
        }
        let new_values = &new_values - &prev_values;
        let new_values = &new_values - &values;

        values.extend(prev_values.iter());
        prev_values = new_values;
    }
    values.extend(prev_values);
    values.iter().sum()
}

fn solve2() -> i64 {
    let mut values: HashSet<i64> = HashSet::new();
    let mut prev_values: HashSet<i64> = HashSet::from([0]);
    while !prev_values.is_empty() {
        let mut new_values: HashSet<i64> = HashSet::new();
        for value in prev_values.iter() {
            new_values.extend(next(*value));
        }
        let new_values = &new_values - &prev_values;
        let new_values = &new_values - &values;
        let new_values = new_values.into_iter().filter(|x| x <= &9999).collect();

        values.extend(prev_values.iter());
        prev_values = new_values;
    }
    values.extend(prev_values);
    values.iter().sum()
}
