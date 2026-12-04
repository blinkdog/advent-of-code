// main.rs

use std::fs;

pub const GROUND: char = '.';
pub const TREE: char = '#';

pub struct Forest {
    pub acres: Vec<char>,
    pub height: usize,
    pub width: usize,
}

impl Forest {
    pub fn new(input: &str) -> Forest {
        // cook the input into something delicious
        let lines: Vec<&str> = input
            .split("\n")
            .filter(|x| !x.is_empty())
            .map(|x| x.trim())
            .collect();

        // determine how wide our forest is (it better be consistent!)
        let widths: Vec<usize> = lines.iter().map(|x| x.len()).collect();
        let max_width = widths.iter().max().expect("Unable to survey Forest max()");
        let min_width = widths.iter().min().expect("Unable to survey Forest min()");
        if min_width != max_width {
            panic!("Forest survey error: min_width:{}, max_width:{}", min_width, max_width);
        }

        // stuff the entire forest into a handy vector
        let mut acres: Vec<char> = Vec::new();
        for line in &lines {
            let mut survey = line.trim().chars().collect();
            acres.append(&mut survey);
        }

        // check to make sure there are no shenanigans with the forest size or composition
        if *min_width != lines.len() {
            panic!("Forest survey error: width:{}, height:{}", min_width, lines.len());
        }
        if *min_width * lines.len() != acres.len() {
            panic!("Forest survey error: width:{}, height:{}, acres.len():{}", min_width, lines.len(), acres.len());
        }
        for acre in &acres {
            match *acre {
                GROUND => {},
                TREE => {},
                _ => { panic!("Ut oh! Illegal logging detected in the Forest!"); }
            }
        }

        // return the Forest to the caller
        Forest { acres, height: lines.len(), width: *min_width }
    }

    pub fn count_afforestation(&self) -> usize {
        self.afforestation().len()
    }

    pub fn afforestation(&self) -> Vec<Afforestation> {
        let mut afforestation = Vec::new();

        for y in 0..self.height-1 {
            for x in 0..self.width-1 {
                // skip anything that isn't a tree
                let index = y*self.width + x;
                if self.acres[index] != TREE { continue; }
                // now that we've found a potential upper left corner
                let x1 = x;
                let y1 = y;
                // for each possible square size
                for size in 1..=self.max_square(x, y) {
                    // skip it if there's no tree in the upper right corner
                    let x2 = x1 + size;
                    let ur_index = y*self.width + x2;
                    if self.acres[ur_index] != TREE { continue; }
                    // now that we've found a potential upper right corner
                    let y2 = y+size;
                    let ll_index = y2*self.width + x1;
                    let lr_index = y2*self.width + x2;
                    // skip it, unless BOTH of them are trees
                    if self.acres[ll_index] != TREE { continue; }
                    if self.acres[lr_index] != TREE { continue; }
                    // winner, winner, chicken dinner!
                    afforestation.push(Afforestation { x1, y1, x2, y2 });
                }
            }
        }

        afforestation
    }

    fn max_square(&self, x: usize, y: usize) -> usize {
        (self.width-1)-x.max(y)
    }

}

pub struct Afforestation {
    pub x1: usize,
    pub y1: usize,
    pub x2: usize,
    pub y2: usize,
}

fn main() {
    let input = fs::read_to_string("input").expect("input: No such file or directory");
    let forest = Forest::new(&input);
    let count = forest.count_afforestation();
    println!("{}", count);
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
    fn test_input_contains_141_lines() {
        let input = fs::read_to_string("input").expect("input: No such file or directory");
        let lines: Vec<&str> = input
            .split("\n")
            .filter(|x| !x.is_empty())
            .collect();
        assert_eq!(141, lines.len());
    }

    #[test]
    fn test_input_contains_1536_trees() {
        let input = fs::read_to_string("input").expect("input: No such file or directory");
        let lines: Vec<&str> = input
            .split("\n")
            .filter(|x| !x.is_empty())
            .collect();

        let mut tree_count = 0;
        for line in lines {
            for col in line.chars() {
                if col == TREE {
                    tree_count = tree_count + 1;
                }
            }
        }

        assert_eq!(1536, tree_count);
    }

    #[test]
    fn test_input_contains_a_forest() {
        let input = fs::read_to_string("input").expect("input: No such file or directory");
        let forest = Forest::new(&input);
        assert_eq!(141, forest.height);
        assert_eq!(141, forest.width);
    }

    #[test]
    fn test_forest_count_afforestation_00() {
        let input = "#...#\n.....\n.....\n.....\n#...#\n";
        let forest = Forest::new(&input);
        assert_eq!(1, forest.count_afforestation());
    }

    #[test]
    fn test_forest_count_afforestation_01() {
        let input = ".#..#\n.....\n.....\n.#..#\n.....\n";
        let forest = Forest::new(&input);
        assert_eq!(1, forest.count_afforestation());
    }

    #[test]
    fn test_forest_count_afforestation_02() {
        let input = ".....\n.....\n.##..\n.##..\n.....\n";
        let forest = Forest::new(&input);
        assert_eq!(1, forest.count_afforestation());
    }

    #[test]
    fn test_forest_count_afforestation_03() {
        let input = "#.###\n.##.#\n##.##\n.#.#.\n.##.#\n";
        let forest = Forest::new(&input);
        assert_eq!(1, forest.count_afforestation());
    }

    #[test]
    fn test_forest_count_afforestation_04() {
        let input = "#..#\n.##.\n.##.\n#..#\n";
        let forest = Forest::new(&input);
        assert_eq!(2, forest.count_afforestation());
    }

    #[test]
    fn test_forest_count_afforestation_05() {
        let input = "#...#\n.....\n..#.#\n.....\n#.#.#\n";
        let forest = Forest::new(&input);
        assert_eq!(2, forest.count_afforestation());
    }

    #[test]
    fn test_forest_count_afforestation_06() {
        let input = "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n";
        let forest = Forest::new(&input);
        assert_eq!(2, forest.count_afforestation());
    }

    #[test]
    fn test_forest_count_afforestation_07() {
        let input = ".##..\n.##.#\n.....\n#.##.\n..##.\n";
        let forest = Forest::new(&input);
        assert_eq!(2, forest.count_afforestation());
    }

    #[test]
    fn test_forest_count_afforestation_08() {
        let input = "#.#.#\n.....\n#.#.#\n.....\n#.#.#\n";
        let forest = Forest::new(&input);
        assert_eq!(5, forest.count_afforestation());
    }

    #[test]
    fn test_forest_count_afforestation_09() {
        let input = "#####\n#####\n#####\n#####\n#####\n";
        let forest = Forest::new(&input);
        assert_eq!(30, forest.count_afforestation());
    }

    #[test]
    fn test_forest_max_square() {
        let input = "#####\n#####\n#####\n#####\n#####\n";
        let forest = Forest::new(&input);
        assert_eq!(4, forest.max_square(0,0));
        assert_eq!(3, forest.max_square(0,1));
        assert_eq!(3, forest.max_square(1,0));
        assert_eq!(3, forest.max_square(1,1));
        assert_eq!(2, forest.max_square(0,2));
        assert_eq!(2, forest.max_square(2,1));
        assert_eq!(1, forest.max_square(0,3));
        assert_eq!(1, forest.max_square(3,0));
        assert_eq!(1, forest.max_square(3,3));
        assert_eq!(0, forest.max_square(4,0));
    }

    #[test]
    fn test_for_inversion_00() {
        let mut count = 0;
        for _ in 1..0 {
            count = count + 1;
        }
        assert_eq!(0, count);
    }

    #[test]
    fn test_for_inversion_01() {
        let mut count = 0;
        for _ in 1..1 {
            count = count + 1;
        }
        assert_eq!(0, count);
    }

    #[test]
    fn test_for_inversion_02() {
        let mut count = 0;
        for _ in 1..2 {
            count = count + 1;
        }
        assert_eq!(1, count);
    }

    #[test]
    fn test_for_inversion_03() {
        let mut count = 0;
        for _ in 1..=1 {
            count = count + 1;
        }
        assert_eq!(1, count);
    }

    #[test]
    fn test_for_inversion_04() {
        let mut count = 0;
        for _ in 1..=0 {
            count = count + 1;
        }
        assert_eq!(0, count);
    }

}
