// Invalid IDs are the same string of digits, repeated.
// Invalid IDs therefore have to have a multiple of 2 length.
// We should be able to generate the set of invalid IDs...
//   1. From the start number, cut off the leading half and iterate.
//   2. If the range contains the number formed from the current prefix, add 1.

use std::str::FromStr;
use std::env;

struct Range {
    start: u64,
    end: u64,
}

impl Range {
    fn new(input: &str) -> Self {
        let pair: Vec<u64> = input.split('-').map(|num_str: &str| {
            u64::from_str(num_str).unwrap()
        }).collect();
        let start = pair[0];
        let end = pair[1];
        Self { start, end }
    }

    // fn in_incl(self, to_compare: u64) -> bool {
    //     self.start <= to_compare && self.end >= to_compare
    // }

    fn invalid_in_range(&self) -> Vec<u64> {
        let mut c = next_invalid(self.start);
        let mut result = if is_invalid(self.start) { vec![self.start] } else { vec![] };
        while c <= self.end {
            result.push(c);
            // println!("at {}, next {}", c, next_invalid(c));
            c = next_invalid(c);
        }
        return result;
    }
}

fn is_invalid(candidate: u64) -> bool {
    let digitstr: String = candidate.to_string();
    let l = digitstr.len();
    if l % 2 == 1 {
        return false;
    }
    let half_l = (l / 2) as u32;
    let prefix = candidate / 10_u64.pow(half_l);
    let postfix = candidate % 10_u64.pow(half_l);
    return prefix == postfix;
}

fn next_invalid(from_int: u64) -> u64 {
    // If the number has an odd number of digits, e.g. 999, then
    // the next invalid number is whatever comes after the start of the next
    // number of digits' range, e.g. 1000 -> 1010.
    let digitstr: String = from_int.to_string();
    let l = digitstr.len();
    let half_l = if l % 2 == 0 { l / 2 } else { l / 2 + 1 } as u32;
    let multiplier = 10_u64.pow(half_l);
    let mut prefix = if l % 2 == 0 {
        from_int / multiplier // e.g. if from_int is 5078, len is 4, 10^2 = 100, we'll get 50.
    } else {
        multiplier / 10
    };
    println!("{from_int} -> multiplier = {multiplier}, prefix = {prefix}");

    // Increment 1 if l is even and postfix is > prefix
    if l % 2 == 0 {
        let postfix = from_int % multiplier;
        if postfix >= prefix {
            prefix += 1;
        }
    }

    let prefixdigitstr: String = prefix.to_string();
    let doubler = 10_u64.pow(prefixdigitstr.len() as u32);

    return prefix * doubler + prefix; // e.g. 5078 --> prefix is 50, becomes 51, half_l is 2, we get 51 * 1000 + 51 = 5151
}

fn main() {
    // Read in the file provided as the first argument.
    let args = env::args().collect::<Vec<String>>();
    let path = &args[1];
    let input = std::fs::read_to_string(&path).expect(&format!["Couldn't find file \"{path}\""]);

    // Parse input
    let ranges: Vec<Range> = input
        .split(",")
        .map(|s: &str| Range::new(s))
        .collect();

    let mut to_sum = vec![];
    for range in ranges {
        let invalids = range.invalid_in_range();
        println!("{}-{} has {:?}", &range.start, &range.end, &invalids);
        to_sum.extend(range.invalid_in_range());
    }
    println!("The sum is {}", to_sum.into_iter().sum::<u64>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_invalid_tests() {
        assert_eq!(next_invalid(54), 55);
        assert_eq!(next_invalid(850), 1010);
        assert_eq!(next_invalid(1), 11);
        assert_eq!(next_invalid(5078), 5151);
        assert_eq!(next_invalid(99), 1010);
    }
}
