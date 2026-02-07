
use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Name of the file to load
    #[arg(short, long)]
    input: String,
}

fn main() {
    let args = Args::parse();
    let path = args.input;
    println!("Input file: {}", path);
    let input = std::fs::read_to_string(&path).expect(&format!["Couldn't find file \"{path}\""]);
    
    let lines = input.split('\n').collect::<Vec<&str>>();
    for l in &lines {
        println!["{} <--- {}", find_joltage(l), l];
    }
    let sum: u32 = lines.into_iter().map(find_joltage).sum();
    println!["Joltage (part1) is {sum}"]
    // 17374 is too low.
    // 17554 is right.
}

fn find_joltage(line: &str) -> u32 {
    let nums = line.chars().map(|s: char| { s.to_digit(10).unwrap() }).collect::<Vec<u32>>();
    let idx = idx_of_max(&nums);
    
    // If idx is the last element, look for the largest number to the left.
    // Otherwise, look for the largest to the right.
    // E.g. 4859 --> find 8, because we have 9, for 89; 4895 --> find 5, because we have 9, for 95.
    if idx == nums.len() - 1 {
        let left = &nums[..idx];
        let first = left.iter().max().unwrap();
        return first * 10 + nums[idx];
    } else {
        let right = &nums[idx+1..];
        let last = right.iter().max().unwrap();
        return nums[idx] * 10 + last;
    }
}

fn idx_of_max(line: &Vec<u32>) -> usize {
    line.iter()
        .enumerate()
        .max_by(|(i, a), (ii, b)| if a != b { a.cmp(b) } else { ii.cmp(i) })
        .map(|(index, _)| index)
        .unwrap()
}
