advent_of_code::solution!(10);

use std::collections::HashMap;

use pathfinding::directed::{
    astar::astar,
    dijkstra::{dijkstra, dijkstra_all},
};

#[derive(Clone, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub struct Pos(isize, isize);

const DIRECTIONS: [(isize, isize); 4] = [
    (0, -1), // Up
    (0, 1),  // Down
    (-1, 0), // Left
    (1, 0),  // Right
];

// Part 1
impl Pos {
    /// Each move costs 1, and all four directions are considered so paths can turn at edges
    pub fn successors(&self, grid: &Vec<Vec<char>>) -> Vec<(Pos, usize)> {
        let &Pos(x, y) = self;
        DIRECTIONS
            .iter()
            .filter_map(|&(dx, dy)| {
                // neighbors
                let nx = x + dx;
                let ny = y + dy;

                // Exclude positions outside the grid or occupied by a wall.
                if nx >= 0
                    && ny >= 0
                    && ny < grid.len() as isize
                    && nx < grid[ny as usize].len() as isize
                    && grid[ny as usize][nx as usize] != '#'
                {
                    // one step
                    Some((Pos(nx, ny), 1))
                } else {
                    None
                }
            })
            .collect()
    }
}

pub fn find_positions(grid: &Vec<Vec<char>>, search: char) -> Vec<Pos> {
    let positions: Vec<Pos> = grid
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter().enumerate().filter_map(move |(x, &cell)| {
                if cell == search {
                    Some(Pos(x as isize, y as isize))
                } else {
                    None
                }
            })
        })
        .collect();

    positions
}

// https://docs.rs/pathfinding/latest/pathfinding/directed/dijkstra/fn.dijkstra.html
pub fn part_one(input: &str) -> Option<u64> {
    let regions: Vec<&str> = input.split("\n\n").collect();
    let mut total: u64 = 1;

    for region in &regions {
        let grid: Vec<Vec<char>> = region.lines().map(|line| line.chars().collect()).collect();
        let start_positions = find_positions(&grid, '@');
        let shelter_positions = find_positions(&grid, 'S');

        let mut region_total: u64 = 0;

        for start in start_positions {
            let mut results = Vec::new();
            for shelter in &shelter_positions {
                let result = dijkstra(&start, |p| p.successors(&grid), |p| p == shelter);
                if result.is_some() {
                    results.push(result.unwrap());
                }
            }

            // add the shortest path to total
            results.sort_by_key(|f| f.1);
            region_total += results[0].1 as u64;
        }
        total *= region_total;
    }
    Some(total)
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
// all robots pos after move (all move in the same direction, if a crystal is in the way it stays)
pub struct State {
    robots: Vec<Pos>,
}

// Part 2
impl State {
    // get possible paths
    pub fn successors(&self, grid: &Vec<Vec<char>>) -> Vec<(State, usize)> {
        let mut successors = Vec::new();

        for &(dx, dy) in &DIRECTIONS {
            let mut new_robots = Vec::new();

            // iterate over robots
            for Pos(x, y) in &self.robots {
                let nx = x + dx;
                let ny = y + dy;

                if nx >= 0
                    && ny >= 0
                    && ny < grid.len() as isize
                    && nx < grid[ny as usize].len() as isize
                    && grid[ny as usize][nx as usize] != '#'
                {
                    // Robot can move
                    new_robots.push(Pos(nx, ny));
                } else {
                    // Robot cannot move
                    new_robots.push(Pos(*x, *y));
                }
            }

            // updated pos of the robots
            let next_state = State { robots: new_robots };

            // each moved 1 step
            successors.push((next_state, 1));
        }

        successors
    }

    /// check if all robots are in the shelter
    pub fn is_goal(&self, shelters: &Vec<Pos>) -> bool {
        self.robots.iter().all(|robot| shelters.contains(robot))
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let regions: Vec<&str> = input.split("\n\n").collect();
    let mut total: u64 = 1;
    // let mut region_count = 1;

    for region in &regions {
        let grid: Vec<Vec<char>> = region.lines().map(|line| line.chars().collect()).collect();
        let start_positions = find_positions(&grid, '@');
        let shelter_positions = find_positions(&grid, 'S');

        let start_positions = start_positions;

        // set all robots to the inital position
        let initial_state = State {
            robots: start_positions,
        };

        // only one result because all robots should go the same path
        
        // distance from every cell to its nearest shelter (grid is undirected)
        let mut dist: HashMap<Pos, usize> = HashMap::new();
        for shelter in &shelter_positions {
            // shelter is 0 steps from a shelter
            dist.insert(shelter.clone(), 0);

            // https://docs.rs/pathfinding/latest/pathfinding/directed/dijkstra/fn.dijkstra_all.html
            // dijkstra_all determines all reachable nodes from a starting point (shelter) as well as the minimum cost to reach them and a possible optimal parent node

            // searches outward from one shelter over the grid
            let reachable_nodes = dijkstra_all(shelter, |p| p.successors(&grid));

            for (pos, (_, steps)) in reachable_nodes {
                // 
                let min_of_all_shelters = dist.entry(pos).or_insert(steps);
                *min_of_all_shelters = (*min_of_all_shelters).min(steps);
            }
        }

        // every robot needs at least its own distance to a shelter 
        // A* = similar to dijkstra but directed (reduces checks) - great video online (https://www.youtube.com/watch?v=88I6IidylGc&t=16s)
        let result = astar(
            &initial_state,
            |state| state.successors(&grid),
            |state| state.robots.iter().map(|r| dist[r]).max().unwrap_or(0),
            |state| state.is_goal(&shelter_positions),
        )
        .unwrap();

        total *= result.1 as u64;

        // println!("{region_count}");
        // region_count += 1;
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
        let result_two = part_one(&&advent_of_code::template::read_file_part("examples", DAY,2));
        assert_eq!(result_two, Some(28));
    }

    #[test]
    fn test_part_two() {
        let result_two = part_two(&&advent_of_code::template::read_file_part("examples", DAY,2));
        assert_eq!(result_two, Some(21));
        let result_three = part_two(&&advent_of_code::template::read_file_part("examples", DAY,3));
        assert_eq!(result_three, Some(16));
        let result_four = part_two(&&advent_of_code::template::read_file_part("examples", DAY,4));
        assert_eq!(result_four, Some(34));
    }
}
