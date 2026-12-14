use std::collections::{HashMap, HashSet, VecDeque};

use itertools::Itertools;

use crate::helpers::{self};

pub fn solve(filename: &str) {
    let input = helpers::read_file(filename);
    let part_1;
    let mut part_2 = (0, 0);

    // ---
    struct GridGraph {
        nodes: HashSet<u32>,
        edges: HashMap<u32, HashSet<u32>>,
    }

    impl GridGraph {
        fn new() -> Self {
            GridGraph {
                nodes: HashSet::new(),
                edges: HashMap::new(),
            }
        }

        fn add_node(&mut self, node: u32) {
            self.nodes.insert(node);
        }

        fn add_edge(&mut self, node_1: u32, node_2: u32) {
            self.edges.entry(node_1).or_default().insert(node_2);
            self.edges.entry(node_2).or_default().insert(node_1);
        }

        fn corners(&self) -> Vec<u32> {
            self.edges
                .iter()
                .filter(|(_, edges)| edges.len() == 2)
                .map(|(n, _)| n)
                .copied()
                .collect()
        }

        fn find_nodes_at_dist(&self, start_node: u32, target_dist: u32) -> HashSet<u32> {
            if !self.nodes.contains(&start_node) {
                panic!("{start_node} not in graph");
            }

            if target_dist == 0 {
                return HashSet::from([start_node]);
            }

            let mut current_dist = 0;
            let mut visited: HashSet<u32> = HashSet::new();
            let mut queue = VecDeque::from([start_node]);

            while !queue.is_empty() {
                for _ in 0..queue.len() {
                    if let Some(n) = queue.pop_front() {
                        if !visited.contains(&n) {
                            visited.insert(n);
                            queue.extend(self.edges.get(&n).unwrap_or(&HashSet::new()));
                        }
                    }
                }

                current_dist += 1;

                if current_dist == target_dist {
                    break;
                }
            }

            queue.into_iter().collect()
        }

        fn find_dist_between_nodes(&self, start_node: u32, end_node: u32) -> i32 {
            if !self.nodes.contains(&start_node) {
                panic!("{start_node} not in graph");
            }

            if !self.nodes.contains(&end_node) {
                panic!("{end_node} not in graph");
            }

            if start_node == end_node {
                return 0;
            }

            let mut current_dist = 0;
            let mut visited: HashSet<u32> = HashSet::new();
            let mut queue = VecDeque::from([start_node]);

            while !queue.is_empty() {
                for _ in 0..queue.len() {
                    if let Some(n) = queue.pop_front() {
                        if n == end_node {
                            return current_dist;
                        }

                        if !visited.contains(&n) {
                            visited.insert(n);
                            queue.extend(self.edges.get(&n).unwrap_or(&HashSet::new()));
                        }
                    }
                }

                current_dist += 1;
            }
            -1
        }
    }

    fn find_coords_at_dist(x: i32, y: i32, target_dist: u32) -> HashSet<(i32, i32)> {
        let mut coords = HashSet::new();

        let pairs = (0..=target_dist as i32)
            .zip((0..=target_dist as i32).rev())
            .collect_vec();
        for (i, j) in pairs {
            coords.extend(
                [
                    (x + i, y + j),
                    (x + i, y - j),
                    (x - i, y + j),
                    (x - i, y - j),
                ]
                .iter(), // .filter(|(a, b)| is_within_bounds(*a, *b, grid_size as i32, grid_size as i32)),
            )
        }
        coords
    }

    // ---

    let mut grid_graph = GridGraph::new();

    for line in input.lines() {
        let split_line = line
            .split(|c| c == '-' || c == ',')
            .map(|str| str.parse::<u32>().unwrap())
            .collect_vec();
        split_line.iter().enumerate().for_each(|(i, n)| {
            grid_graph.add_node(*n);
            if i != 0 {
                grid_graph.add_edge(split_line[0], *n);
            }
        });
    }

    let grid_size = grid_graph.nodes.len().isqrt();
    let grid_height = grid_size as u32 - 1;
    let corners = grid_graph.corners();

    part_1 = corners
        .iter()
        .map(|&c| grid_graph.find_nodes_at_dist(c, grid_height))
        .reduce(|a, b| a.intersection(&b).cloned().collect())
        .unwrap()
        .drain()
        .next()
        .unwrap();

    // ---

    let fixed_points = if filename == "06X" {
        vec![(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]
    } else {
        vec![(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]
    };

    let target_node = if filename == "06X" { 7 } else { 2026 };

    // naive manhattan trilateration from 3 given points first.
    let possible_points = fixed_points
        .iter()
        .map(|(start_node, (a, b))| {
            find_coords_at_dist(
                *a,
                *b,
                grid_graph.find_dist_between_nodes(*start_node, target_node) as u32,
            )
        })
        .into_iter()
        .reduce(|a, b| a.intersection(&b).cloned().collect())
        .unwrap();

    if possible_points.len() == 1 {
        part_2 = *possible_points.iter().next().unwrap();
    } else {
        // do more work: figure out coordinates of center and corner nodes so we have a total of 8 nodes to trilaterate from
        let possible_centers = fixed_points
            .iter()
            .map(|(start_node, (a, b))| {
                find_coords_at_dist(
                    *a,
                    *b,
                    grid_graph.find_dist_between_nodes(*start_node, part_1) as u32,
                )
            })
            .into_iter()
            .reduce(|a, b| a.intersection(&b).cloned().collect())
            .unwrap();

        for center in possible_centers {
            let (cx, cy) = center;
            let corner_dist = grid_height as i32 / 2;
            let possible_corners = vec![
                (cx - corner_dist, cy - corner_dist),
                (cx - corner_dist, cy + corner_dist),
                (cx + corner_dist, cy - corner_dist),
                (cx + corner_dist, cy + corner_dist),
            ];

            let possible_dists = possible_corners
                .iter()
                .map(|(a, b)| {
                    fixed_points
                        .iter()
                        .map(|(_, (i, j))| (a - i).abs() + (b - j).abs())
                        .collect_vec()
                })
                .collect_vec();

            let actual_dists = corners
                .iter()
                .map(|c| {
                    fixed_points
                        .iter()
                        .map(|(start_node, _)| grid_graph.find_dist_between_nodes(*start_node, *c))
                        .collect_vec()
                })
                .collect_vec();

            let mut dists_1 = possible_dists.clone();
            dists_1.sort();
            let mut dists_2 = actual_dists.clone();
            dists_2.sort();

            if dists_1 == dists_2 {
                let corner_points = corners
                    .iter()
                    .enumerate()
                    .map(|(i, c)| {
                        (
                            *c,
                            possible_corners[possible_dists
                                .iter()
                                .find_position(|x| **x == actual_dists[i])
                                .unwrap()
                                .0],
                        )
                    })
                    .collect_vec();

                let mut extended_fixed_points = fixed_points.clone();
                extended_fixed_points.push((part_1, center));
                extended_fixed_points.extend(corner_points);

                let mut target_coord = extended_fixed_points
                    .iter()
                    .map(|(start_node, (a, b))| {
                        find_coords_at_dist(
                            *a,
                            *b,
                            grid_graph.find_dist_between_nodes(*start_node, target_node) as u32,
                        )
                    })
                    .into_iter()
                    .reduce(|a, b| a.intersection(&b).cloned().collect())
                    .unwrap();

                if target_coord.len() == 1 {
                    part_2 = target_coord.drain().next().unwrap();
                } else {
                    println!(
                        "ERROR: Trilateration failed to narrow it down to one coordinate with 8 known points. Consider mapping out the whole grid?"
                    );
                    println!("Candidates found: {:?}", target_coord);
                    println!("(Ignore faulty part_2 below.)");
                    println!("");
                }
                break;
            }
        }
    }

    println!("--- Running for Day 6, file: {filename}.txt ---");
    println!("Part 1: {part_1}");
    println!("Part 2: {:?}", part_2);
}
