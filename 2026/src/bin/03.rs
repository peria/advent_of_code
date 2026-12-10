fn main() {
    let data = input_data();
    println!("{}", solve1(&data));
    println!("{}", solve2(&data));
}

fn input_data() -> Vec<Vec<char>> {
    let mut data = Vec::new();
    for line in std::io::stdin().lines() {
        data.push(line.unwrap().trim().chars().collect());
    }
    data
}

fn solve1(data: &Vec<Vec<char>>) -> i64 {
    let n = data.len();
    let m = data[0].len();
    let mut value = 0;
    for i in 0..n {
        for j in 0..m {
            if data[i][j] != '#' {
                continue;
            }
            for k in 1..n {
                if i + k >= n || j + k >= m {
                    break;
                }
                if data[i + k][j] == '#' && data[i][j + k] == '#' && data[i + k][j + k] == '#' {
                    value += 1;
                }
            }
        }
    }
    value
}

fn solve2(data: &Vec<Vec<char>>) -> i64 {
    let n = data.len();
    let m = data[0].len();
    let mut value = 0;
    for i in 0..n {
        for j in 0..m {
            if data[i][j] != '#' {
                continue;
            }
            for di in 0..n {
                let di = di as i64;
                for dj in 1..m {
                    let dj = dj as i64;
                    let (i1, j1) = (i as i64 + di, j as i64 + dj);
                    let (i2, j2) = (i1 + dj, j1 - di);
                    let (i3, j3) = (i2 - di, j2 - dj);
                    if i1 < 0 || i1 >= n as i64 || j1 < 0 || j1 >= m as i64 {
                        continue;
                    }
                    if i2 < 0 || i2 >= n as i64 || j2 < 0 || j2 >= m as i64 {
                        continue;
                    }
                    if i3 < 0 || i3 >= n as i64 || j3 < 0 || j3 >= m as i64 {
                        continue;
                    }
                    if data[i1 as usize][j1 as usize] == '#'
                        && data[i2 as usize][j2 as usize] == '#'
                        && data[i3 as usize][j3 as usize] == '#'
                    {
                        value += 1;
                    }
                }
            }
        }
    }
    value
}
