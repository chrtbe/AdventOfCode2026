advent_of_code::solution!(3);
use combinations::Combinations;
use std::collections::HashSet;

pub fn parse_grid(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>()
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid = parse_grid(input);

    let mut square_count = 0;

    for row in 0..grid.len() {
        square_count += check_vertical_square(&grid, row);
    }

    Some(square_count)
}

pub fn check_vertical_square(grid: &Vec<Vec<char>>, row: usize) -> u64 {
    let mut square_count = 0;
    let edge_pos = grid[row]
        .iter()
        .enumerate()
        .filter(|(_, c)| **c == '#')
        .map(|(col, _)| col)
        .collect::<Vec<usize>>();

    if edge_pos.len() < 2 {
        // Not enough edges to form a square
        return 0;
    } else if edge_pos.len() == 2 {
        // Only two edges, check if they can form a square
        let left_edge = edge_pos[0];
        let right_edge = edge_pos[1];
        let is_square = check_square(&grid, row, left_edge, right_edge);

        if is_square {
            square_count += 1;
        }
        return square_count;
    }

    let combinations: Vec<Vec<usize>> = Combinations::new(edge_pos.clone(), 2).collect();

    for i in 0..combinations.len() {
        let left_edge = combinations[i][0];
        let right_edge = combinations[i][1];

        let is_square = check_square(&grid, row, left_edge, right_edge);
        if is_square {
            square_count += 1;
        }
    }

    square_count
}

pub fn parse_points(input: &str) -> HashSet<(i64, i64)> {
    input
        .lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(move |(c, _)| (r as i64, c as i64))
        })
        .collect()
}

pub fn part_two(input: &str) -> Option<u64> {
    let points = parse_points(input);
    Some(count_squares(&points))
}

pub fn count_squares(points: &HashSet<(i64, i64)>) -> u64 {
    let mut square_count = 0;
    for &(r1, c1) in points {
        for &(r2, c2) in points {
            let (dr, dc) = (r2 - r1, c2 - c1);
            // each square has exactly one edge direction with dc > 0, dr >= 0;
            // only looking at one side of that edge counts each square once
            if dc <= 0 || dr < 0 {
                continue;
            }
            // rotate edge (dr, dc) by 90° to get the other two corners
            if points.contains(&(r1 + dc, c1 - dr)) && points.contains(&(r2 + dc, c2 - dr)) {
                square_count += 1;
            }
        }
    }

    square_count
}

pub fn check_square(
    grid: &Vec<Vec<char>>,
    row: usize,
    left_edge: usize,
    right_edge: usize,
) -> bool {
    let diff = right_edge.abs_diff(left_edge);

    // row is out of bounds check
    if row + diff >= grid.len() {
        // Not enough rows below to form a square
        return false;
    }

    // check if square is vertical
    let bottom_first = grid[row + diff][right_edge];
    let bottom_second = grid[row + diff][left_edge];
    let is_square = bottom_first == '#' && bottom_second == '#';

    if is_square {
        return true;
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
        assert_eq!(part_two(&"#######\n".repeat(7)), Some(196));
        assert_eq!(part_two("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n"), Some(5));
        assert_eq!(part_two("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n"), Some(6));
        assert_eq!(part_two(".#...\n....#\n.....\n#....\n...#.\n"), Some(1));
    }
}
