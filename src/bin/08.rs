advent_of_code::solution!(8);

pub fn part_one(input: &str) -> Option<String> {
    // slow approach
    let parts: Vec<&str> = input
        .lines()
        .map(|line| line.split_once(": ").unwrap().1)
        .collect();
    let mut password = parts[0].to_string();
    let start = parts[1].parse::<usize>().unwrap();
    let length = parts[2].parse::<usize>().unwrap();

    let mut index = 1;

    while password.len() < length + start {
        let mut s: String = String::new();
        password[(index - 1)..(index * 2 - 1)].clone_into(&mut s);

        s = s.chars().rev().collect();

        password += &s.to_string();

        index += 1;
    }

    let mut final_password: String = String::new();

    password[start - 1..start + length - 1].clone_into(&mut final_password);

    Some(final_password)
}

/// Each new letter is a copy of an earlier letter, so to find any letter you follow the copies back until you land in the seed
pub fn part_two(input: &str) -> Option<String> {
    // Step k copies k latters starting from k-1 (seed[k-1..2k-1])
    // index:  0 1 2 3 4 | 5 | 6 7 | 8 9 10 | ...
    //         a b c d e | a | c b | e d c  | ...
    //         seed      | s1| s2  |  s3    | ...
    // To find out which step made a positon, we need to look in which block it falls into (9 falls in s3)
    // index 9 is the 2nd letter of block 3 (j=1) --> 2nd letter of the block comes from index 3 (because it gets reversed)
    // Formula: 2k - 2 - j
    //
    // Index = 9
    // 9 = block 3              -> k = 3
    // 2nd letter of that block -> j = 1
    // 2*3 - 2 - 1 = 3 | seed[3] = d
    //
    // Index = 5
    // 5 = block 1              -> k = 1
    // 1st letter of that block -> j = 0
    // 2*1 - 2 - 0 =  | seed[0] = a

    let parts: Vec<&str> = input
        .lines()
        .map(|line| line.split_once(": ").unwrap().1)
        .collect();
    let mut seed = parts[0].to_string();
    let start = parts[1].parse::<u64>().unwrap() + 100000000000000;
    let length = parts[2].parse::<u64>().unwrap();

    let mut password = String::new();

    // get the char for each pos based on math
    for index in 0..length {
        let character = get_char_at_pos(seed.clone(), start - 1 + index).to_string();
        password += &character;
    }

    Some(password)
}

/// Follows the copies back until the position is inside the seed (seed length)
fn get_char_at_pos(seed: String, mut position: u64) -> char {
    let seed_length = seed.len() as u64;

    while position >= seed_length {
        // the blocks start after the initial seed
        let offset_after_seed = position - seed_length;

        // step(step+1)/2 > offset
        // step² + step  > 2offset
        // step² + step - 2offset > 0          -> positive root: k = (-1 + sqrt(1 + 8o)) / 2
        // step > (sqrt(8offset + 1) - 1) / 2
        // step = floor((sqrt(8offset + 1) - 1) / 2) + 1
        let mut step = ((8 * offset_after_seed + 1).isqrt() - 1) / 2 + 1;

        // seed + blocks 1..step-1
        // block_start(step) = seed_length + (1 + 2 + ... + (step-1))
        // block_start(step) = seed_length + (step-1)*step/2
        let block_start = seed_length + (step - 1) * step / 2;
        let index_in_block = position - block_start;

        // block k is password[k-1..=2k-2] reversed -> source = 2k - 2 - j  (derivation step 3)
        // the source may still be in a generated block, so the loop repeats (step 4)
        position = 2 * step - 2 - index_in_block;
    }

    seed.chars().nth(position as usize).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()))
    }
}
