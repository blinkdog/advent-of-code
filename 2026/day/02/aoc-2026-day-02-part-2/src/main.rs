// main.rs

use std::collections::{HashMap, HashSet};
use std::fs;
use std::iter;

use itertools::Itertools;

fn main() {
    let topo = SimpleTopology::new("roygbv");
    let longest = topo.greedy_sequence('r', HashSet::from(['r','o','y','g','v']));

    let input = fs::read_to_string("input").expect("input: No such file or directory");
    let prog = Program::new(&input);
    let counts = prog.count_targets();

    let mut longest_prog: Vec<Target> = Vec::new();

    for target in longest {
        let mut rep_seq = iter::repeat_n(target, *counts.get(&target).unwrap()).collect();
        longest_prog.append(&mut rep_seq);
    }

    let distance = topo.walk_distance(0, longest_prog);

    println!("{}", distance);
}

pub type Distance = usize;
pub type Position = usize;
pub type Target = char;

pub trait Topology {
    fn step(&self, p: Position, t: Target) -> (Position, Distance);
    fn walk_distance(&self, pos: Position, prog: Vec<Target>) -> usize;
}

pub struct SimpleTopology {
    pub waypoints: Vec<Target>,
}

impl SimpleTopology {
    pub fn new(input: &str) -> Self {
        SimpleTopology { waypoints: input.chars().collect() }
    }

    pub fn is_distinct(&self) -> bool {
        let mut known: HashSet<char> = HashSet::new();
        for c in self.waypoints.iter() {
            if known.contains(c) { return false; }
            known.insert(*c);
        }
        true
    }

    pub fn len(&self) -> usize {
        return self.waypoints.len()
    }

    pub fn target_distance(&self, start: Target) -> HashMap<Target, Distance> {
        // find the position of the provided target
        let mut position = 0;
        for i in 0..self.len() {
            if self.waypoints[i] == start {
                position = i;
            }
        }
        // compute the distance to all targets
        let mut distances = HashMap::new();
        for waypoint in &self.waypoints {
            let (_, distance) = self.step(position, *waypoint);
            distances.insert(*waypoint, distance);
        }
        distances
    }

    pub fn greedy_sequence(&self, start: Target, choices: HashSet<Target>) -> Vec<Target> {
        let mut longest = Vec::new();

        let mut remaining_choices = choices.clone();
        let mut current = start;

        while remaining_choices.len() > 0 {
            longest.push(current);
            remaining_choices.remove(&current);
            let distances = self.target_distance(current);
            let mut distances_by_size: Vec<(&char, &usize)> = distances.iter().collect();
            distances_by_size.sort_by(|x, y| y.1.cmp(x.1));
            for biggest in distances_by_size {
                if remaining_choices.contains(biggest.0) {
                    current = *biggest.0;
                    break;
                }
            }
        }

        longest
    }
}

impl Topology for SimpleTopology {
    fn step(&self, p: Position, t: Target) -> (Position, Distance) {
        let waylen = self.waypoints.len();
        let index = p % waylen;
        let mut steps = 0;
        for step in 1..waylen+1 {
            steps = steps + 1;
            let step_index = (index + step) % waylen;
            if self.waypoints[step_index] == t {
                return (step_index, steps)
            }
        }
        (0, 0)
    }

    fn walk_distance(&self, pos: Position, prog: Vec<Target>) -> Distance {
        let mut cur_pos = pos;
        for next_target in prog {
            let (_, distance) = self.step(cur_pos, next_target);
            cur_pos = cur_pos + distance;
        }
        cur_pos - pos
    }
}


pub struct Program {
    pub steps: Vec<Target>,
}

impl Program {
    pub fn new(input: &str) -> Self {
        let lines: Vec<&str> = input
            .split("\n")
            .filter(|x| !x.is_empty())
            .collect();
        Program { steps: lines[0].chars().collect() }
    }

    pub fn count_targets(&self) -> HashMap<Target, usize> {
        self.steps.iter().counts_by(|t| *t)
    }
}

// ----------------------------------------------------------------------------
// ----------------------------------------------------------------------------
// ----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, iter};

    #[test]
    fn test_always_succeed() {
        assert!(true);
    }

    #[test]
    fn test_input_exists() {
        assert!(fs::exists("input").expect("input: No such file or directory"));
    }

    #[test]
    fn test_input_contains_1_line() {
        let input = fs::read_to_string("input").expect("input: No such file or directory");
        let lines: Vec<&str> = input
            .split("\n")
            .filter(|x| !x.is_empty())
            .collect();
        assert_eq!(1, lines.len());
    }

    #[test]
    fn test_input_program_contains_1053_instructions() {
        let input = fs::read_to_string("input").expect("input: No such file or directory");
        let lines: Vec<&str> = input
            .split("\n")
            .filter(|x| !x.is_empty())
            .collect();
        assert_eq!(1053, lines[0].len());
    }

    #[test]
    fn test_topology_len() {
        let topo = SimpleTopology::new("roygbv");
        assert_eq!(6, topo.len());
        let topo = SimpleTopology::new("abcdefgfedcba");
        assert_eq!(13, topo.len());
    }

    #[test]
    fn test_topology_step() {
        let topo = SimpleTopology::new("roygbv");
        // For example, using ^ to mark the robot's current position, suppose the robot had a program of `obbvb``:
        // roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
        // ^ initial robot position

        // roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
        //  ^ robot travels distance 1 to next orange waypoint
        assert_eq!((1, 1), topo.step(0, 'o'));

        // roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
        //     ^ robot travels distance 3 to next blue waypoint
        assert_eq!((4, 3), topo.step(1, 'b'));

        // roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
        //           ^ robot travels distance 6 to next blue waypoint
        assert_eq!((4, 6), topo.step(4, 'b'));
    }

    #[test]
    fn test_topology_walk() {
        let topo = SimpleTopology::new("roygbv");
        let distance = topo.walk_distance(0, "obbvb".chars().collect());
        // After these instructions, the robot has traveled a total distance of 16.
        assert_eq!(16, distance);
    }

    #[test]
    fn test_walk_distance_input() {
        let input = fs::read_to_string("input").expect("input: No such file or directory");
        let lines: Vec<&str> = input
            .split("\n")
            .filter(|x| !x.is_empty())
            .collect();
        let program: Vec<Target> = lines[0].chars().collect();
        let topo = SimpleTopology::new("roygbv");
        let distance = topo.walk_distance(0, program);
        assert_eq!(3798, distance);
    }

    #[test]
    fn test_program() {
        let prog = Program::new("obbvb");
        assert_eq!(5, prog.steps.len());
    }

    #[test]
    fn test_program_count_targets() {
        let prog = Program::new("obbvb");
        assert_eq!(HashMap::from([
            ('b', 3),
            ('o', 1),
            ('v', 1),
        ]),
        prog.count_targets());

        let prog = Program::new("roygbv");
        assert_eq!(HashMap::from([
            ('r', 1),
            ('o', 1),
            ('y', 1),
            ('g', 1),
            ('b', 1),
            ('v', 1),
        ]),
        prog.count_targets());
    }

    #[test]
    fn test_input_count_targets() {
        let input = fs::read_to_string("input").expect("input: No such file or directory");
        let prog = Program::new(&input);
        assert_eq!(HashMap::from([
            ('r', 181),
            ('o', 236),
            ('y', 270),
            ('g', 214),
            ('v', 152),
        ]),
        prog.count_targets());
    }

    #[test]
    fn test_topology_target_distance() {
        let topo = SimpleTopology::new("roygbv");
        let distances = topo.target_distance('r');
        assert_eq!(HashMap::from([
            ('r', 6),
            ('o', 1),
            ('y', 2),
            ('g', 3),
            ('b', 4),
            ('v', 5),
        ]),
        distances);
    }

    #[test]
    fn test_topology_greedy_sequence() {
        let topo = SimpleTopology::new("roygbv");
        let longest = topo.greedy_sequence('r', HashSet::from(['r','o','y','g','b','v']));
        assert_eq!(Vec::from(['r', 'v', 'b', 'g', 'y', 'o']), longest);
    }

    #[test]
    fn test_input_greedy_sequence() {
        let topo = SimpleTopology::new("roygbv");
        let longest = topo.greedy_sequence('r', HashSet::from(['r','o','y','g','v']));
        assert_eq!(Vec::from(['r', 'v', 'g', 'y', 'o']), longest);
    }

    #[test]
    fn test_iter_repeat_n() {
        let mut longest: Vec<char> = Vec::new();

        let mut rs: Vec<char> = iter::repeat_n('r', 6).collect();
        longest.append(&mut rs);

        let mut os: Vec<char> = iter::repeat_n('o', 5).collect();
        longest.append(&mut os);

        let mut ys: Vec<char> = iter::repeat_n('y', 4).collect();
        longest.append(&mut ys);

        assert_eq!("rrrrrroooooyyyy", String::from_iter(longest));
    }
}
