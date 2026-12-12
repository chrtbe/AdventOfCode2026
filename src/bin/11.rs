use std::collections::HashSet;

advent_of_code::solution!(11);

#[derive(Clone, Copy)]
enum Operation {
    Add(i64),
    Reflect(i64),
} // + or -
#[derive(Clone, Copy)]
enum Condition {
    Lt(i64),
    Gt(i64),
} // < or >
struct Instruction {
    op: Operation,
    cond: Option<Condition>,
} // + or - and if condition

type Range = (i64, i64); // from - to

fn parse_input(line: &str) -> Instruction {
    let p: Vec<&str> = line.split_whitespace().collect();
    let op = if p[2] == "acc" {
        let k: i64 = p[4].parse().unwrap();
        Operation::Add(if p[3] == "+" { k } else { -k })
    } else {
        let c: i64 = p[2].parse().unwrap();
        if p[3] == "-" {
            Operation::Reflect(c)
        } else {
            Operation::Add(c)
        }
    };
    let cond = (p.len() > 5).then(|| {
        let t: i64 = p[8].parse().unwrap();
        if p[7] == "<" {
            Condition::Lt(t)
        } else {
            Condition::Gt(t)
        }
    });
    Instruction { op, cond }
}

pub fn perform_instruction(mut acc: i64, instruction: &str) -> i64 {
    let mut parts: Vec<&str> = instruction.split_whitespace().collect();

    // check if if exists
    if parts.len() > 5 {
        let condition_val = parts[8].parse::<i64>().unwrap();

        // not smaller than condition_val
        if parts[7] == "<" && acc >= condition_val {
            return acc;
        }
        // not bigger than condition_val
        if parts[7] == ">" && acc <= condition_val {
            return acc;
        }
    }

    if parts[4] != "acc" {
        let val = parts[4].parse::<i64>().unwrap();
        // + or -
        if parts[3] == "+" {
            acc += val;
        } else {
            acc -= val;
        }
    } else {
        let val = parts[2].parse::<i64>().unwrap();
        // + or -
        if parts[3] == "+" {
            acc += val;
        } else {
            acc = val - acc;
        }
    }

    acc
}

fn undo((lower, higher): Range, operation: Operation) -> Range {
    match operation {
        Operation::Add(k) => (lower - k, higher - k),
        Operation::Reflect(c) => (c - higher, c - lower),
    }
}

// all x where the condition is true
fn true_range(condition: Condition) -> Range {
    match condition {
        Condition::Lt(t) => (i64::MIN, t - 1),
        Condition::Gt(t) => (t + 1, i64::MAX),
    }
}

// all x where the condition is false
fn false_range(condition: Condition) -> Range {
    match condition {
        Condition::Lt(t) => (t, i64::MAX),
        Condition::Gt(t) => (i64::MIN, t),
    }
}

// too slow: parses everything for each call and uses concrete values
// pub fn perform_reversed_instruction(acc: i64, instruction: &str) -> Vec<i64> {
//     let parts: Vec<&str> = instruction.split_whitespace().collect();

//     // Undo the operation
//     let mut undone;
//     if parts[2] == "acc" {
//         let val: i64 = parts[4].parse().unwrap();
//         if parts[3] == "+" {
//             undone = acc - val;
//         } else {
//             undone = acc + val;
//         }
//     } else {
//         // acc = c - acc   (reflection is its own inverse)
//         let val: i64 = parts[2].parse().unwrap();
//         if parts[3] == "-" {
//             undone = val - acc;
//         } else {
//             undone = acc - val;
//         }
//     };

//     // no condition -> exactly one possibility
//     if parts.len() <= 5 {
//         return vec![undone];
//     }

//     // conditional: check both branches independently
//     let condition_val: i64 = parts[8].parse().unwrap();

//     let mut result = Vec::new();
//     // line ran: condition true for undone
//     if (parts[7] == "<" && undone < condition_val) || (parts[7] == ">" && undone > condition_val) {
//         result.push(undone);
//     }

//     // line skipped: condition false for acc
//     if !((parts[7] == "<" && acc < condition_val) || (parts[7] == ">" && acc > condition_val)) {
//         result.push(acc);
//     }
//     result
// }

/// Get the intersecting Range (values in both reduce the range of possible values that result in 2026)
fn intersect(a: Range, b: Range) -> Option<Range> {
    let (lower, higher) = (a.0.max(b.0), a.1.min(b.1));
    (lower <= higher).then_some((lower, higher))
}

fn merge(mut v: Vec<Range>) -> Vec<Range> {
    v.sort_unstable();
    let mut out: Vec<Range> = Vec::with_capacity(v.len());
    for r in v {
        if let Some(last) = out.last_mut() {
            if r.0 <= last.1.saturating_add(1) {
                // overlapping or touching
                last.1 = last.1.max(r.1);
                continue;
            }
        }
        out.push(r);
    }
    out
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut acc = 2026;
    let instructions = input.lines();

    for instruction in instructions {
        acc = perform_instruction(acc, instruction);
    }

    Some(acc as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    // let goal = 2026;

    // // reversed lines
    // let instructions: Vec<&str> = input.lines().rev().collect();

    // // list of accs that could match produce 2026 per instruction
    // let mut accs: HashSet<i64> = HashSet::new();
    // // first accs is 2026
    // accs.insert(goal);

    // for instruction in instructions {
    //     let mut new_accs_for_instruction: Vec<i64> = Vec::new();
    //     for acc in &accs {
    //         new_accs_for_instruction.append(&mut perform_reversed_instruction(*acc, instruction));
    //     }

    //     // overwrite accs
    //     accs.clear();
    //     accs.extend(new_accs_for_instruction);
    // }

    // println!("{:?}", accs.len());

    let instructions: Vec<Instruction> = input.lines().map(|line| parse_input(line)).collect();
    let mut ranges: Vec<Range> = vec![(2026, 2026)];

    for instruction in instructions.iter().rev() {
        // at max 2 options are possible for if
        // for instructions without if only 1
        let mut next = Vec::with_capacity(ranges.len() * 2);
       
        for &range in &ranges {
            let u = undo(range, instruction.op);
           
            // check if a if is in the condition included
            match instruction.cond {
                // only undo is possible
                None => next.push(u),
                // max 2 options are possible (skip is valid and unskipped)
                Some(c) => {
                    if let Some(x) = intersect(u, true_range(c)) {
                        next.push(x);
                    } // line ran
                    if let Some(x) = intersect(range, false_range(c)) {
                        next.push(x);
                    } // line skipped
                }
            }
        }
        ranges = merge(next);
    }

    Some(ranges.iter().map(|&(lower, higher)| (higher - lower + 1) as u64).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}
