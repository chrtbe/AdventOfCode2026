advent_of_code::solution!(5);
use std::collections::HashSet;

pub fn part_one(input: &str) -> Option<u64> {
    // limit to max because there is no digit limit on the microwave
    Some(reachable_sum(input, 3, u64::MAX))
}

pub fn part_two(input: &str) -> Option<u64> {
    // screen shows at most four digits; run until nothing new is reachable
    // set limit to 9999 to ensure the screen is not exceeded (4 digits)
    Some(reachable_sum(input, usize::MAX, 9999))
}

// Sum of numbers reachable from 0 in at most `presses` button presses
pub fn reachable_sum(input: &str, presses: usize, limit: u64) -> u64 {
    let buttons: Vec<String> = input.split_whitespace().map(strip_string).collect();
    perform_presses(&buttons, presses, limit).iter().sum()
}

pub fn strip_string(s: &str) -> String {
    s.replace("[", "").replace("]", "")
}

pub fn perform_presses(buttons: &[String], presses: usize, limit: u64) -> HashSet<u64> {
    // graph like structure
    // perform each combination from 0..n once and use the previous results to perform new button clicks
    let mut reachable: HashSet<u64> = HashSet::from([0]);
    let mut newly_reached = reachable.clone();
    for _ in 0..presses {
        newly_reached = newly_reached
            .iter()
            .flat_map(|&n| {
                // perform action again for all available buttons on the existing presses (+= button press)
                buttons.iter().map(move |b| perform_action(n, b))
            })
            .filter(|n| {
                // check if value is withing limit (part 2 = 4 digits) and not already explored
                // only keep new and valid entries
                *n <= limit && !reachable.contains(n)}
            )
            .collect();
        // no new entries anymore
        if newly_reached.is_empty() {
            break;
        }
        // append new entries
        reachable.extend(&newly_reached);
    }
    reachable
}

pub fn perform_action(input: u64, action: &str) -> u64 {
    let digits = input.to_string();
    let parse = |s: &str| s.parse::<u64>().unwrap_or(0); // empty string (bksp on 1 digit) -> 0
    if action == "bksp" {
        parse(&digits[..digits.len() - 1])
    } else if action == "oct" {
        parse(&format!("{:o}", input))
    } else if let Some((from, to)) = action.split_once("->") {
        parse(&digits.replace(from, to))
    } else if let Some(div) = action.strip_prefix('/') {
        input / parse(div)
    } else if let Some(mul) = action.strip_prefix('*') {
        input.checked_mul(parse(mul)).unwrap_or(u64::MAX)
    } else {
        parse(&(digits + action))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
