

use std::collections::{HashMap, HashSet};

use super::{find_path, parse_pair, read_input};

/// One instruction as an equation: sum(coefficient * position of key) = (x, y)
struct Equation {
    terms: Vec<(String, f64)>,
    x: f64,
    y: f64,
}

/// X can't be reached by following instructions forward (its chain contains keys which
/// are never on the left), so the keys part 1 can't place are solved with equations
///
/// e.g. "A is between N and B", A = 0,0, B = 5,0
///   -> equation 2A - N - B = 0 -> N = 2A - B = -5,0
pub fn locate_with_equations(input: &str) -> HashMap<String, (i64, i64)> {
    let instructions = read_input(input);
    let mut known = place_with_part_one(&instructions);
    let equations = build_equations(&instructions);
    let (column_of, mut matrix) = to_matrix(&equations, &known);
    let solved = solve_equations(&mut matrix, column_of.len());
    add_solved(&mut known, &column_of, &solved);
    known
}

/// Every key part 1 find_path can place by following instructions forward (all keys on the left side)
fn place_with_part_one(instructions: &HashMap<&str, Vec<&str>>) -> HashMap<String, (i64, i64)> {
    let mut known = HashMap::new();
    for key in instructions.keys() {
        find_path(key, instructions, &mut known, &mut HashSet::new());
    }
    known
}

/// between and from lines as equations
fn build_equations(instructions: &HashMap<&str, Vec<&str>>) -> Vec<Equation> {
    let mut equations = vec![];
    for (key, texts) in instructions {
        for text in texts {
            if let Some(between) = text.strip_prefix("is between ") {
                // A = (B + C) / 2
                // 2A = B + C
                // 2A - B - C = 0
                let (a, b) = between.split_once(" and ").unwrap();
                equations.push(Equation {
                    terms: vec![(key.to_string(), 2.0), (a.to_string(), -1.0), (b.to_string(), -1.0)],
                    x: 0.0,
                    y: 0.0,
                });
            } else if let Some((offset, from)) = text
                .strip_prefix("is ")
                .and_then(|t| t.split_once(" from "))
            {
                // key = from + offset
                // key - from = offset
                let (dx, dy) = parse_pair(offset);
                equations.push(Equation {
                    terms: vec![(key.to_string(), 1.0), (from.to_string(), -1.0)],
                    x: dx as f64,
                    y: dy as f64,
                });
            }
        }
    }
    equations
}

/// Turns equations into number rows for the solver
/// Returns the column of each unknown key, and rows of
/// [coefficients of the unknowns..., right-hand side x, right-hand side y]
fn to_matrix(
    equations: &[Equation],
    known: &HashMap<String, (i64, i64)>,
) -> (HashMap<String, usize>, Vec<Vec<f64>>) {

    // give each unknown key its own column number (0, 1, 2, …)
    let mut column_of: HashMap<String, usize> = HashMap::new();
    for equation in equations {
        // every key in this equation, left or right side
        for (key, _) in &equation.terms {
            // known keys are plain numbers, they need no column
            if !known.contains_key(key) && !column_of.contains_key(key) {
                column_of.insert(key.clone(), column_of.len());
            }
        }
    }

    let unknown_count = column_of.len();
    let mut matrix = vec![];
    for equation in equations {
        let mut row = vec![0.0; unknown_count + 2];
        (row[unknown_count], row[unknown_count + 1]) = (equation.x, equation.y);
        for (key, coefficient) in &equation.terms {
            match known.get(key) {
                // known key: move its value to the right-hand side
                Some(&(known_x, known_y)) => {
                    row[unknown_count] -= coefficient * known_x as f64;
                    row[unknown_count + 1] -= coefficient * known_y as f64;
                }
                None => row[column_of[key]] += coefficient,
            }
        }
        // skip equations about keys that are all known already
        if row[..unknown_count].iter().any(|&c| c != 0.0) {
            matrix.push(row);
        }
    }
    (column_of, matrix)
}

/// Adds every key the solver placed to what part 1 found
fn add_solved(
    known: &mut HashMap<String, (i64, i64)>,
    column_of: &HashMap<String, usize>,
    solved: &HashMap<usize, (i64, i64)>,
) {
    for (key, column) in column_of {
        if let Some(&pos) = solved.get(column) {
            known.insert(key.clone(), pos);
        }
    }
}

/// below this a coefficient counts as zero 
const ZERO_TOLERANCE: f64 = 1e-9;

/// Returns the columns (unknown keys) whose value is fully determined
fn solve_equations(matrix: &mut [Vec<f64>], unknown_count: usize) -> HashMap<usize, (i64, i64)> {
    let (x, y) = (unknown_count, unknown_count + 1); // right-hand side columns
    // (row, column): that row now solves for that column's unknown
    let mut pivots = vec![];
    for column in 0..unknown_count {
        let pivot_row = pivots.len();
        // the remaining row with the largest coefficient keeps rounding errors small
        let Some(best) = (pivot_row..matrix.len())
            .max_by(|&i, &j| matrix[i][column].abs().total_cmp(&matrix[j][column].abs()))
        else {
            break;
        };
        if matrix[best][column].abs() < ZERO_TOLERANCE {
            continue; // no equation says anything new about this unknown
        }
        matrix.swap(pivot_row, best);

        // scale the pivot row so this unknown has coefficient 1
        let leading = matrix[pivot_row][column];
        matrix[pivot_row].iter_mut().for_each(|v| *v /= leading);

        // remove this unknown from every other row
        let pivot = matrix[pivot_row].clone();
        for (i, row) in matrix.iter_mut().enumerate() {
            let factor = row[column];
            if i != pivot_row && factor.abs() > ZERO_TOLERANCE {
                row.iter_mut().zip(&pivot).for_each(|(v, p)| *v -= factor * p);
            }
        }
        pivots.push((pivot_row, column));
    }

    // rows without a pivot must now read 0 = 0, otherwise the instructions contradict each other
    for row in &matrix[pivots.len()..] {
        assert!(
            row[x].abs() < 1e-6 && row[y].abs() < 1e-6,
            "instructions contradict each other"
        );
    }

    // determined = the row has no other unknowns left
    pivots
        .into_iter()
        .filter(|&(row, column)| {
            (0..unknown_count).all(|j| j == column || matrix[row][j].abs() < ZERO_TOLERANCE)
        })
        .map(|(row, column)| (column, (matrix[row][x].round() as i64, matrix[row][y].round() as i64)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solves_backwards() {
        let known = locate_with_equations(
            "A is between NDSMC and B\nA is at 0,0\nB is at 5,0\nC is +1,+1 from D\nC is at 3,3",
        );
        assert_eq!(known["NDSMC"], (-5, 0));
        assert_eq!(known["D"], (2, 2));
    }
}
