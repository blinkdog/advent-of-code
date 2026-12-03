// main.rs

use std::collections::HashSet;
use std::fs;

fn main() {
    let input = fs::read_to_string("input").expect("input: No such file or directory");
    let lines: Vec<&str> = input
        .split("\n")
        .filter(|x| !x.is_empty())
        .collect();
    let program: Vec<Target> = lines[0].chars().collect();
    let topo = SimpleTopology::new("roygbv");
    let distance = topo.walk_distance(0, program);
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

    fn walk_distance(&self, pos: Position, prog: Vec<Target>) -> usize {
        let mut cur_pos = pos;
        for next_target in prog {
            let (_, distance) = self.step(cur_pos, next_target);
            cur_pos = cur_pos + distance;
        }
        cur_pos - pos
    }
}

// ----------------------------------------------------------------------------
// ----------------------------------------------------------------------------
// ----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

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
}
