use std::collections::{HashMap, HashSet};

advent_of_code::solution!(6);

type Graph = HashMap<u64, HashSet<u64>>; 


pub fn format_input(input: &str) -> Graph {
    let mut graph: Graph = HashMap::new();

    for line in input.lines() {
        let parts: Vec<&str> = line.split("-").collect();
        let id = parts[0].parse::<u64>().unwrap();
        let connectors = parts[1];

        graph.entry(id).or_default();

        for connector in connectors.split(",") {
            let entry = connector.trim().parse::<u64>().unwrap();
            // insert the connection in both directions
            // 1-2 means the same thing as 2-1
            graph.entry(entry).or_default().insert(id);
            graph.entry(id).or_default().insert(entry);
        }
    }

    graph
}

fn get_middle(mut graph: Graph) -> u64 {

    // strip the graph from the outer layer till only one item is left
    while graph.len() > 1 {
        let ring: Vec<u64> = graph
            .iter()
            // entries with less than 4 connections are on the outer ring
            .filter(|(_, v)| v.len() < 4)
            .map(|(k, _)| *k)
            .collect();

        for id in &ring {
            if let Some(values) = graph.remove(id) {
                for neighbor in values {
                    if let Some(neighbors) = graph.get_mut(&neighbor) {
                        neighbors.remove(id);
                    }
                }
            }
        }
    }

    *graph.keys().next().unwrap()
}

pub fn part_one(input: &str) -> Option<u64> {
    let middle = get_middle(format_input(input));
    Some(middle)
}

pub fn part_two(input: &str) -> Option<String> {
    Some(place_light(input, [(47, 30), (29, 59), (56, 35)], 2026))
}

type Coordinate = (i64, i64);
type LightPositions = HashMap<u64, Coordinate>;
type Orientation = (i64, i64, i64, i64);

// 4 rotations, then 4 flips
const ORIENTATIONS: [Orientation; 8] = [(1, 0, 0, 1), (0, -1, 1, 0), (-1, 0, 0, -1), (0, 1, -1, 0),
                                        (1, 0, 0, -1), (-1, 0, 0, 1), (0, 1, 1, 0), (0, -1, -1, 0)];

// find the flip/rotation + spacing that puts lights 1, 2, 3 on their target coordinates,
fn place_light(input: &str, target_coordinates: [Coordinate; 3], wanted_light: u64) -> String {
    let light_positions = lay_out_lights_on_grid(&format_input(input));
    let to_target_coordinate = find_alignment(&light_positions, target_coordinates);
    let (x, y) = to_target_coordinate(light_positions[&wanted_light]);
    format!("{x},{y}")
}

fn lay_out_lights_on_grid(graph: &Graph) -> LightPositions {
    // puts light 1 at (0,0) and keep placing neighbours until nothing changes
    let mut light_positions = starting_positions(graph);
    loop {
        let newly_placed_lights = place_next_lights(graph, &light_positions);
        if newly_placed_lights.is_empty() {
            return light_positions;
        }
        light_positions.extend(newly_placed_lights);
    }
}

fn starting_positions(graph: &Graph) -> LightPositions {
    // light 1 plus two | neighbours
    let right_neighbour = *graph[&1].iter().next().unwrap();
    let up_neighbour = *graph[&1]
        .iter()
        .find(|&&neighbour| neighbour != right_neighbour && shared_square_corner(graph, right_neighbour, neighbour, 1).is_some())
        .unwrap();
    HashMap::from([(1, (0, 0)), (right_neighbour, (1, 0)), (up_neighbour, (0, 1))])
}

fn place_next_lights(graph: &Graph, light_positions: &LightPositions) -> Vec<(u64, Coordinate)> {
    // every unplaced light that can be positioned from an already placed neighbour
    let mut newly_placed_lights = vec![];
    for &placed_light in light_positions.keys() {
        let neighbours = &graph[&placed_light];
        for &unplaced_neighbour in neighbours.iter().filter(|light| !light_positions.contains_key(light)) {
            for &placed_neighbour in neighbours.iter().filter(|light| light_positions.contains_key(light)) {
                if let Some(position) =
                    position_of_unplaced_neighbour(graph, light_positions, placed_light, placed_neighbour, unplaced_neighbour)
                {
                    newly_placed_lights.push((unplaced_neighbour, position));
                }
            }
        }
    }
    newly_placed_lights
}

fn position_of_unplaced_neighbour(
    graph: &Graph,
    light_positions: &LightPositions,
    placed_light: u64,
    placed_neighbour: u64,
    unplaced_neighbour: u64,
) -> Option<Coordinate> {
    // where an unplaced_neighbour goes, judged from placed_neighbour (both are neighbours of placed_light)
    let (placed_x, placed_y) = light_positions[&placed_light];
    let (neighbour_x, neighbour_y) = light_positions[&placed_neighbour];
    match shared_square_corner(graph, placed_neighbour, unplaced_neighbour, placed_light) {
        // the two neighbours sit straight across from each other
        None => Some((2 * placed_x - neighbour_x, 2 * placed_y - neighbour_y)),
        // square placed_light, placed_neighbour, opposite_corner, unplaced_neighbour:
        // unplaced = placed_light + opposite_corner - placed_neighbour
        Some(opposite_corner) => {
            let (corner_x, corner_y) = light_positions.get(&opposite_corner)?;
            Some((placed_x + corner_x - neighbour_x, placed_y + corner_y - neighbour_y))
        }
    }
}

fn shared_square_corner(graph: &Graph, first_light: u64, second_light: u64, corner_light: u64) -> Option<u64> {
    // the light that closes a square with first_light and second_light around corner_light
    graph[&first_light]
    .iter()
    // if one exists, the two lights are | neighbours of corner_light, not opposite ones
        .find(|&&candidate| candidate != corner_light && graph[&second_light].contains(&candidate))
        .copied()
}


fn find_alignment(light_positions: &LightPositions, target_coordinates: [Coordinate; 3]) -> impl Fn(Coordinate) -> Coordinate {
    // try every spacing and orientation; return the grid-to-target mapping that fits lights 1, 2, 3.
    let [light_1_target, light_2_target, light_3_target] = target_coordinates;
    let light_1_grid = light_positions[&1];
    for light_spacing in 1..=100 {
        for orientation in ORIENTATIONS {
            let to_target_coordinate =
                move |grid: Coordinate| to_target(grid, light_1_grid, light_1_target, orientation, light_spacing);
            if to_target_coordinate(light_positions[&2]) == light_2_target
                && to_target_coordinate(light_positions[&3]) == light_3_target
            {
                return to_target_coordinate;
            }
        }
    }

    // should never happen (throw error if it does)
    panic!("no orientation fits");
}

fn to_target(
    (grid_x, grid_y): Coordinate,
    light_1_grid: Coordinate,
    light_1_target: Coordinate,
    (x_from_x, x_from_y, y_from_x, y_from_y): Orientation,
    light_spacing: i64,
) -> Coordinate {
    // move a grid coordinate so light 1 lands on its target, rotated/flipped and stretched by the spacing.
    let (offset_x, offset_y) = (grid_x - light_1_grid.0, grid_y - light_1_grid.1);
    (
        light_1_target.0 + light_spacing * (x_from_x * offset_x + x_from_y * offset_y),
        light_1_target.1 + light_spacing * (y_from_x * offset_x + y_from_y * offset_y),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let input = advent_of_code::template::read_file("examples", DAY);
        assert_eq!(place_light(&input, [(11, 20), (10, 22), (12, 20)], 7), "12,22");
    }
}
