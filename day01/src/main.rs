use std::str::FromStr;

const NUM_READINGS: i32 = 100;

fn main() {
    // Read in the file provided as the first argument.
    let path = args_iter().next().expect("Missing argument");
    let input = std::fs::read_to_string(&path).expect(&format!["Couldn't find file \"{path}\""]);

    let lines = input.split("\n");

    // Read the direction and value from each line.
    let mut reading = 50; // Dial always starts at 50.
    let mut password = 0u32;
    let mut clicks = 0i32;
    println!("The dial starts by pointing at {reading}.");
    for line in lines {
        let sign = match line.chars().next().unwrap() {
            'R' => 1,
            'L' => -1,
            _ => panic!("Line should have started with L or R")
        };
        let magnitude = i32::from_str(&line[1..]).unwrap();
        // Starting at 50, a click occurs for R50, L50; two for R150, L150, etc.
        // Starting at 25, a click occurs for R75, L25; two for R175, L125, etc.
        let excess_clicks = magnitude / NUM_READINGS; // 175 / 100 and 125 / 100 are both 1.
        let remaining_mag = magnitude % NUM_READINGS;
        let first_click = if reading == 0 {
            0
        } else if sign > 0 {
            // 25 + 75 -> 1; 25 + 65 -> 0
            (reading + remaining_mag) / NUM_READINGS
        } else {
            // 25 - 100 - 25 = -100 -> 1; 25 - 100 - 24 = -99 -> 0
            (reading - NUM_READINGS - remaining_mag) / -NUM_READINGS
        };
        let clicks_this_turn = first_click + excess_clicks;
        clicks += clicks_this_turn;
        reading = (reading + sign * magnitude).rem_euclid(NUM_READINGS);
        print!("The dial is rotated {line} to point at {reading}.");
        if clicks_this_turn > 0 && reading != 0 {
            println!("; during this rotation, it points at 0 {clicks_this_turn} time(s)");
        } else {
            println!("");
        }
        if reading == 0 {
            password += 1;
        }
    }

    println!("The password is: {password}");
    println!("Total clicks: {clicks}");
    // 9510 is too high.
    // 6289 is right.
}

// Utils lifted from 2022

/// Take a string of input separated by a particular separator and create a vector of parsed values.
/// E.g. str_to_vec::<i32>("1 2 5 9", " ") --> [1,2,5,9]
pub fn str_to_vec<T>(separable: &str, separator: &str) -> Vec<T> 
    where T: std::str::FromStr
{
    separable.split(separator).map(str::parse::<T>).filter_map(|r| r.ok()).collect::<Vec<T>>()
}

#[test]
fn str_to_vec_test() {
    assert_eq!(str_to_vec::<i32>("1 2 5 9", " "), [1,2,5,9]);
    assert_eq!(str_to_vec::<i32>("1\n2\n5\n9\n", "\n"), [1,2,5,9]);
}

/// Iterate over all the arguments input into the program, excluding the program's name.
pub fn args_iter() -> impl Iterator<Item = String> {
  let args: Vec<String> = std::env::args().collect();
  return args.into_iter().skip(1);
}

