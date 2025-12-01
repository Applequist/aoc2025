use std::result::Result;

fn parse_rot(line: &str) -> Result<i16, &str> {
    println!("Parsing line {}", line);
    let sgn = match &line[0..1] {
        "L" => Ok(-1i16),
        "R" => Ok(1i16),
        _ => Err("Invalid prefix")
    }?;

    let val = match line[1..].parse::<i16>() {
        Ok(v) => v,
        Err(_) => return Err("Invalid suffix"),
    };
    Ok(sgn * val)
}

fn main() {
    let input_str = include_str!("../data/day1_input.txt");

    let pwd = input_str.lines()
        .map(|line| parse_rot(line).expect("[L|R]digit*."))
        .scan(50i16, |state, r| {
            *state = (*state + r) % 100;
            Some(*state)
        })
        .filter(|s| *s == 0)
        .count();
    println!("Password = {}", pwd);
}
