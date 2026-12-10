use std::io::Read;

fn main() {
    let data = input_data();
    println!("{}", solve1(&data));
    println!("{}", solve2(&data));
}

fn input_data() -> Vec<String> {
    let mut buffer = String::new();
    std::io::stdin()
        .read_to_string(&mut buffer)
        .expect("Fail to read STDIN");
    buffer.lines().map(|s| s.trim().into()).collect()
}

fn solve1(data: &Vec<String>) -> i64 {
    data.iter().map(golf).sum()
}

fn solve2(data: &Vec<String>) -> i64 {
    let data: String = data.concat();
    golf(&data)
}

fn golf(s: &String) -> i64 {
    let n = s.len();
    for d in 1..n {
        let mut valid = true;
        for (i, mut c) in s.chars().enumerate().take(d) {
            for j in (i + d..n).step_by(d) {
                let cc = s.chars().nth(j).unwrap();
                if cc == '?' || cc == c {
                    continue;
                }
                if c == '?' {
                    c = cc;
                    continue;
                }
                valid = false;
                break;
            }

            if !valid {
                break;
            }
        }
        if valid {
            return d as i64;
        }
    }
    n as i64
}
