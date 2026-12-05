advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    let barcodes = input.lines();
    let costs = barcodes.map(shortest_repeating_len);
    let total: usize = costs.sum();

    Some(total as u64)
}

fn shortest_repeating_len(barcode: &str) -> usize {

    let barcode_len = barcode.chars().count(); 
    let mut instructions = vec!['?'; barcode_len];
    (1..=barcode_len).find(|&instruction_count| fits_len(barcode, instruction_count, &mut instructions)).unwrap_or(1)

}

// Check if a character fits into a group of characters represented by a slot
fn fits_group(slot: &mut char, color: char) -> bool {

    if color == '?' {
        // wildcard character, can fit into any group
        return true;
    }else{

        // if the slot is empty, fill it with the color and return true
        if *slot == '?' {
            *slot = color;
            return true;
        }else{
            // if filled, check if the color matches the slot
            return *slot == color;
        }
        
    }

    
}

fn fits_len(barcode: &str, instruction_count: usize, instructions: &mut [char]) -> bool {
    instructions[..instruction_count].fill('?');

    barcode.chars().enumerate().all(|(i, color)| {
        let slot = &mut instructions[i % instruction_count];
        fits_group(slot, color)
    })
}

pub fn part_two(input: &str) -> Option<u64> {

    // remove newlines from the input
    let barcode = input.replace("\n", "");
    let cost = shortest_repeating_len(&barcode);

    Some(cost as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result_01 = part_one("rgbrgbrgbr");
        let result_02 = part_one("?rv");
        let result_03 = part_one("o??v???y");
        let result_04 = part_one("??bg?v??");
        let result_05 = part_one("??b?????");
        let result_06 = part_one("???");
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result_01, Some(3));
        assert_eq!(result_02, Some(2));
        assert_eq!(result_03, Some(5));
        assert_eq!(result_04, Some(4));
        assert_eq!(result_05, Some(1));
        assert_eq!(result_06, Some(1));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&&advent_of_code::template::read_file_part("examples", DAY,2));
        assert_eq!(result, Some(16));
    }
}
