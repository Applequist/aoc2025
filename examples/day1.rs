use std::result::Result;

fn parse_rot(line: &str) -> Result<i64, &str> {
    let val = match line[1..].parse::<i64>() {
        Ok(v) => v,
        Err(_) => return Err("Invalid suffix"),
    };
    match &line[0..1] {
        "L" => Ok(-val),
        "R" => Ok(val),
        _ => Err("Invalid prefix"),
    }
}

struct Dial(i64);

impl Dial {
    fn apply_rot(self, input: &str) -> (i64, i64) {
        input
            .lines()
            .map(|line| parse_rot(line).expect("[L|R]digit*."))
            .fold((self.0, 0i64), |state, r| {
                assert!(state.0 >= 0 && state.0 < 100, "Failed {}", state.0);
                let mut cross = (r / 100).abs();
                let rem = r - 100 * (r / 100);
                let mut next = state.0 + rem;
                if next < 0 {
                    if state.0 != 0 {
                        cross += 1;
                    }
                    next += 100;
                } else if state.0 != 0 && next >= 100 {
                    if state.0 != 0 {
                        cross += 1;
                    }
                    next -= 100;
                } else if next == 0 {
                    cross += 1;
                }
                println!(
                    "{} -- {} --> {} crossing {} time(s)",
                    state.0, r, next, cross
                );
                (next, state.1 + cross)
            })
    }
}

fn main() {
    let input_str = include_str!("../data/day1_input.txt");

    let (_, c) = Dial(50).apply_rot(input_str);
    println!("Password = {}", c);
}
