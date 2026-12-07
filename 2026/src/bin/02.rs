const WAYPOINTS: &str = "roygbv";

fn main() {
    let data = input_data();
    println!("{}", solve1(&data));
    println!("{}", solve2(&data));
}

fn input_data() -> String {
    let mut buffer = String::new();
    std::io::stdin()
        .read_line(&mut buffer)
        .expect("Failed to read line.");
    buffer.trim().to_string()
}

fn solve1(data: &str) -> i64 {
    let mut index = 0;
    let mut value = 0;
    for i in data.chars().map(|c| WAYPOINTS.find(c).unwrap()) {
        value += if index >= i {
            i + WAYPOINTS.len() - index
        } else {
            i - index
        };
        index = i;
    }
    value as i64
}

fn solve2(data: &str) -> i64 {
    const N: usize = WAYPOINTS.len();
    let data: Vec<_> = data.chars().map(|c| WAYPOINTS.find(c).unwrap()).collect();
    let mut count = vec![0; N];
    for &i in data.iter() {
        count[i] += 1;
    }

    let mut value = count[0] * N;
    let mut m = N;
    for c in count.iter().skip(1).rev() {
        m -= 1;
        if c == &0 {
            continue;
        }
        value += m + (c - 1) * N;
        m = N;
    }
    value as i64
}
