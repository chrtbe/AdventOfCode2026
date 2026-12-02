advent_of_code::solution!(1);

pub fn read_input(input: &str) -> Vec<(usize, u64)> {
    
    let mut counts = vec![0u64; 1000]; // shortcut: ids assumed < 1000 (max in input is 994)

    for line in input.lines() {
        counts[line.parse::<usize>().unwrap()] += 1;
    }

    let mut sorted: Vec<_> = counts.into_iter().enumerate().filter(|&(_, c)| c > 0).collect();
    sorted.sort_by_key(|&(_, c)| c);
    sorted
}

pub fn part_one(input: &str) -> Option<u64> {
    let sorted_counts = read_input(input);
    let result: i64 = sorted_counts
        .iter()
        .rev()
        .take(3)
        .map(|&(id, _)| id as i64)
        .product();

    Some(result as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let sorted_counts = read_input(input);
    let result: i64 = sorted_counts.iter().take(3).map(|&(id, _)| id as i64).product();

    Some(result as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
