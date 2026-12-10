advent_of_code::solution!(9);

// Part 1: 
// - start for . with all tile shapes
// - remove edges that point at the edge or at a #
// - for each neighbor that is a tile: only keep tile shapes that agree with them 
//   (both connect to each other (F -) or neither does (|L))
// - one shape left -> place it (shapes with >2 shapes stay .)
// - repeat till no tile changes

// Part 2:
// - try shapes and undo wrong shapes
// - give a cell a list of possible shapes (. = 6, # = 0)
// - Prune
//   - remove a shape if no shape left in the neighboring cell fits it (no shapes left = dead end)
//   - repeat till no changes
// - Loop check
//   - follow the connected tiles that are already decided
//   - should form a closed loop that leaves no other cells out (if cells are left = dead end)
// - Pick
//   - choose the undecided cell with the fewest shapes
// - Guess
//   - fix one of its shapes and go back to Prune
//   - dead-end: undo the guess and try the cell's next shape
//   - all of the cell's shapes fail -> go back to the guess before it (ther must be an earlier problem)

type Grid = Vec<Vec<char>>;
/// For every cell: the tiles that could still go there ('#' cells have none)
type Options = Vec<Vec<Vec<Tile>>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Direction; 4] = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];

    fn opposite(self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    fn offset(self) -> (isize, isize) {
        match self {
            Direction::Up => (-1, 0),
            Direction::Down => (1, 0),
            Direction::Left => (0, -1),
            Direction::Right => (0, 1),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tile {
    Vertical = 2,   // |
    Horizontal = 3, // -
    F = 5,          // F
    Seven = 7,      // 7
    L = 11,         // L
    J = 13,         // J
}

impl Tile {
    const ALL: [Tile; 6] = [
        Tile::Vertical,
        Tile::Horizontal,
        Tile::F,
        Tile::Seven,
        Tile::L,
        Tile::J,
    ];

    /// Get tile enum from char
    fn from_char(c: char) -> Option<Tile> {
        Tile::ALL.into_iter().find(|tile| tile.to_char() == c)
    }

    // Convert tile enum to char
    fn to_char(self) -> char {
        match self {
            Tile::Vertical => '|',
            Tile::Horizontal => '-',
            Tile::F => 'F',
            Tile::Seven => '7',
            Tile::L => 'L',
            Tile::J => 'J',
        }
    }

    fn connects(self, direction: Direction) -> bool {
        use Direction::*;
        match self {
            Tile::Vertical => matches!(direction, Up | Down),
            Tile::Horizontal => matches!(direction, Left | Right),
            Tile::F => matches!(direction, Down | Right),
            Tile::Seven => matches!(direction, Down | Left),
            Tile::L => matches!(direction, Up | Right),
            Tile::J => matches!(direction, Up | Left),
        }
    }

    /// Two tiles side by side fit if both open towards each other, or neither does
    fn fits_next_to(self, neighbor: Tile, dir: Direction) -> bool {
        self.connects(dir) == neighbor.connects(dir.opposite())
    }
}

/// The cell one step from position in direction, or None if that is off the grid
fn step(grid: &Grid, (row, col): (usize, usize), direction: Direction) -> Option<(usize, usize)> {
    let (dr, dc) = direction.offset();
    let row = (row as isize+dr) as usize;
    let col = (col as isize+dc) as usize;
    (row < grid.len() && col < grid[0].len()).then_some((row, col))
}

/// Every (row, col) of the grid
fn positions(grid: &Grid) -> impl Iterator<Item = (usize, usize)> + '_ {
    (0..grid.len()).flat_map(move |row| (0..grid[0].len()).map(move |col| (row, col)))
}

/// tiles that fit at position, judged by the edge, obstacles and already placed neighbors
fn fitting_tiles(grid: &Grid, position: (usize, usize)) -> Vec<Tile> {
    Tile::ALL
        .into_iter()
        .filter(|&tile| {
            Direction::ALL.into_iter().all(|dir| match step(grid, position, dir) {
                None => !tile.connects(dir),
                Some((r, c)) if grid[r][c] == '#' => !tile.connects(dir),
                Some((r, c)) => match Tile::from_char(grid[r][c]) {
                    Some(neighbor) => tile.fits_next_to(neighbor, dir),
                    None => true, // empty neighbor: no constraint yet
                },
            })
        })
        .collect()
}

/// Fill every . that has exactly one fitting tile, until nothing changes
fn fill_obvious(input: &str) -> Grid {
    let mut grid: Grid = input.lines().map(|line| line.chars().collect()).collect();
    loop {
        let mut changed = false;
        for (row, col) in positions(&grid.clone()) {
            if grid[row][col] != '.' {
                continue;
            }
            if let [tile] = fitting_tiles(&grid, (row, col))[..] {
                grid[row][col] = tile.to_char();
                changed = true;
            }
        }
        if !changed {
            return grid;
        }
    }
}

fn print_time(grid: &Grid) -> u64 {
    positions(grid)
        .filter_map(|(row, col)| {
            let tile = Tile::from_char(grid[row][col])?;
            // calculate time
            Some(tile as u64 * (1 + row as u64 + 1000 * col as u64))
        })
        .sum()
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(print_time(&fill_obvious(input)))
}

/// Remove options that have no fitting option next to them, until nothing changes
/// No fitting option next to them means the variant is invalid (eg. F cant have | on it's right side)
/// Returns false if some cell runs out of options
fn remove_impossible(options: &mut Options, grid: &Grid) -> bool {
    loop {
        let before = options.clone();
        for (row, col) in positions(grid) {
            if grid[row][col] == '#' {
                continue;
            }
            options[row][col].retain(|&tile| {
                Direction::ALL.into_iter().all(|dir| match step(grid, (row, col), dir) {
                    None => !tile.connects(dir),
                    Some((r, c)) if grid[r][c] == '#' => !tile.connects(dir),
                    Some((r, c)) => before[r][c]
                        .iter()
                        .any(|&neighbor| tile.fits_next_to(neighbor, dir)),
                })
            });
            if options[row][col].is_empty() {
                return false;
            }
        }
        if *options == before {
            return true;
        }
    }
}

/// False if some tiles close into a loop that leaves other cells out
/// ('.' cells are undecided and count as still open)
fn is_single_loop(grid: &Grid) -> bool {
    
    let mut visited = vec![vec![false; grid[0].len()]; grid.len()];
    let cells = positions(grid).filter(|&(r, c)| grid[r][c] != '#').count();

    // walk every group of connected tiles
    for start in positions(grid) {
    if visited[start.0][start.1] || Tile::from_char(grid[start.0][start.1]).is_none() {
        continue;
    }
    visited[start.0][start.1] = true;
    let mut stack = vec![start];
    let mut size = 0;
    let mut open = false;

    while let Some(position) = stack.pop() {
        size += 1;
        
        // get tile for the position
        let tile = Tile::from_char(grid[position.0][position.1]).unwrap();
        // filter all tiles that do not match out and iterate over the matching ones
        for direction in Direction::ALL.into_iter().filter(|&dir| tile.connects(dir)) {
            
            let Some((r, c)) = step(grid, position, direction) else {
                return false; // out of the grid
            };

            match Tile::from_char(grid[r][c]) {
                Some(neighbor) if neighbor.connects(direction.opposite()) => {}
                None if grid[r][c] == '.' => { open = true; continue; } // undecided yet
                _ => return false, // leads into a dead end
            }
            if !visited[r][c] {
                visited[r][c] = true;
                stack.push((r, c));
            }
        }
    }

    // a closed loop that does not cover every cell can never become the single loop
    if !open && size < cells {
        return false;
    }
    }
    true
}

/// Backtracking: pick the undecided cell with the fewest options, try each one (used for performance)
fn solve(mut options: Options, grid: &Grid) -> Option<Grid> {
    if !remove_impossible(&mut options, grid) {
        return None;
    }

    let mut solved = grid.clone();
    for (r, c) in positions(grid) {
        if let [tile] = options[r][c][..] {
            solved[r][c] = tile.to_char();
        }
    }
    if !is_single_loop(&solved) {
        return None;
    }

    let undecided = positions(grid)
        .filter(|&(r, c)| options[r][c].len() > 1)
        .min_by_key(|&(r, c)| options[r][c].len());

    let Some((row, col)) = undecided else {
        return Some(solved);
    };

    for tile in options[row][col].clone() {
        let mut guess = options.clone();
        guess[row][col] = vec![tile];
        if let Some(solved) = solve(guess, grid) {
            return Some(solved);
        }
    }
    None
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = fill_obvious(input);
    let options = grid
        .iter()
        .map(|line| {
            line.iter()
                .map(|&c| match c {
                    '.' => Tile::ALL.to_vec(),
                    _ => Tile::from_char(c).into_iter().collect(),
                })
                .collect()
        })
        .collect();
    solve(options, &grid).map(|solved| print_time(&solved))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(290521));
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 2));
        assert_eq!(result, Some(50104));
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 3));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(662985));
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 3));
        assert_eq!(result, Some(2663193));
    }
}
