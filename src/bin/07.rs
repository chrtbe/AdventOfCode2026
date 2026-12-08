use std::collections::{HashMap, HashSet};

/**
 * Part 1: start at key SHOVEL and vitis recursive the other positions till the coord of SHOVEL is known
 * Part 2: 
 *   - reuse part 1 code to set known key coordinates as a starting point
 *   - all keys that are on the left side of "is at" do not need further handling
 *   - coordinates of keys that are never on the left side of the input can be found via linear equations
 *   - collect all terms to determine keys with unknown coordinates
 *   - solve linear equation through a matrix
 */

#[path = "07/part2.rs"] 
mod part2;
use part2::locate_with_equations;

advent_of_code::solution!(7);

pub fn part_one(input: &str) -> Option<String> {
    let instructions = read_input(input);
    let pos = find_path(
        "SHOVEL",
        &instructions,
        &mut HashMap::new(),
        &mut HashSet::new(),
    )?;

    Some(format!("{},{}", pos.0, pos.1))
}

pub fn part_two(input: &str) -> Option<String> {
    let pos = locate_with_equations(input).get("X").copied()?;

    Some(format!("{},{}", pos.0, pos.1))
}

pub fn read_input(input: &str) -> HashMap<&str, Vec<&str>> {
    // key = location, value = all instructions for it (the real input repeats keys)
    let mut instructions: HashMap<&str, Vec<&str>> = HashMap::new();

    for line in input.lines() {
        let (key, value) = line.split_once(" ").unwrap();
        instructions.entry(key).or_default().push(value);
    }

    instructions
}

/// None = location can't be resolved (undefined key or cycle), resolve it using linear equations
pub fn find_path(
    key: &str,
    // list of keys and their instructions
    instructions: &HashMap<&str, Vec<&str>>,
    // documentation for keys and their already found coordinates
    found_keys: &mut HashMap<String, (i64, i64)>,
    // documentation of path: stops cycle if a key is already in it (part2)
    visiting: &mut HashSet<String>,
) -> Option<(i64, i64)> {
    // check if the coords were already saved somewhere
    if let Some(&pos) = found_keys.get(key) {
        return Some(pos);
    }

    // get all entries for key
    let options = instructions.get(key)?;

    // None if the key is never defined (never on the left side of the list)
    if !visiting.insert(key.to_string()) {
        return None; // cycle
    }

    // result is per default None
    let mut result = None;

    // iterate over options
    for instruction in options {
        let pos = resolve(instruction, instructions, found_keys, visiting);

        // check if two instructions for the same key give different positons (should never happen)
        if let (Some(prev), Some(new)) = (result, pos) {
            assert_eq!(prev, new, "{key} has conflicting positions");
        }

        // sets the result to the value that is an Option
        result = result.or(pos);
    }

    // remove the key from visiting as it is resolved
    visiting.remove(key);
    // insert key + coords since the coords are now known
    if let Some(pos) = result {
        found_keys.insert(key.to_string(), pos);
    }
    result
}

/// Resolve instructions
fn resolve(
    instruction: &str,
    instructions: &HashMap<&str, Vec<&str>>,
    found_keys: &mut HashMap<String, (i64, i64)>,
    visiting: &mut HashSet<String>,
) -> Option<(i64, i64)> {
    // Is at
    if let Some(coords) = instruction.strip_prefix("is at ") {
        return Some(parse_pair(coords));
    }
    // Between
    if let Some(between) = instruction.strip_prefix("is between ") {
        let (pos1, pos2) = between.split_once(" and ")?;
        let (x1, y1) = find_path(pos1, instructions, found_keys, visiting)?;
        let (x2, y2) = find_path(pos2, instructions, found_keys, visiting)?;
        return Some(((x1 + x2) / 2, (y1 + y2) / 2));
    }
    // Is coords from key
    let (offset, from_key) = instruction.strip_prefix("is ")?.split_once(" from ")?;
    let (dx, dy) = parse_pair(offset);
    let (x, y) = find_path(from_key, instructions, found_keys, visiting)?;
    Some((x + dx, y + dy))
}

/// parse the xxx,yyy string into (i64,i64) coordinates
fn parse_pair(s: &str) -> (i64, i64) {
    let (x, y) = s.split_once(",").unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

}
