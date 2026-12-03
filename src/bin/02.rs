advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let pattern = "roygbv";

    let program: Vec<char> = input.chars().collect();

    
    let first_step = pattern.find(program[0]).unwrap();
    let mut distance = first_step as i64;

    for instruction_idx in 1..program.len() {
        // search pos of instruction in pattern
        let pos_first = pattern.find(program[instruction_idx - 1]).unwrap();
        let pos_second = pattern.find(program[instruction_idx]).unwrap();
        let mut diff = pos_second as i64 - pos_first as i64;
        if diff == 0 {
            diff = 6;
        } else if diff < 0 {
            diff = 6 + diff;
        }

        distance += diff;
    }

    Some(distance as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let ranking: std::collections::HashMap<&str, u64> = {
        let mut m = std::collections::HashMap::new();
        m.insert("r", 1);
        m.insert("v", 2);
        m.insert("b", 3);
        m.insert("g", 4);
        m.insert("y", 5);
        m.insert("o", 6);
        m
    };

    let mut program: Vec<char> = input.chars().collect();
    program.sort_by_key(|&c| {
        ranking.get(&c.to_string().as_str()).copied().unwrap_or(0)
    });
    let program_str: String = program.iter().collect::<String>();
    let distance = part_one(&program_str);
    
    Some(distance.unwrap() + 6 as u64)

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&&advent_of_code::template::read_file_part("examples", DAY,2));
        assert_eq!(result, Some(32));
    }
}
