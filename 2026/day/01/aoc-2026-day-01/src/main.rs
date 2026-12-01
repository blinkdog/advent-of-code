// main.rs
use std::collections::HashMap;
use std::fs;

use itertools::Itertools;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = fs::read_to_string("input")?;
    let lines = input.split("\n");
    let cooked: HashMap<i32, usize> = lines
        .filter_map(|line| line.parse::<i32>().ok())
        .counts_by(|id| id);
    let mut cooked2: Vec<(&i32, &usize)> = cooked.iter()
        .collect();
    cooked2.sort_by(|a, b| b.1.cmp(a.1));

    let mut answer = 1;
    for i in 0..3 {
        let id = *cooked2[i].0 as i32;
        // println!("{}: {}", i, id);
        answer = answer * id;
    }
    // println!("answer: {}", answer);
    println!("{}", answer);
    Ok(())
}

// ----------------------------------------------------------------------------
// ----------------------------------------------------------------------------
// ----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    // use super::*;
    use std::fs;

    use itertools::Itertools;

    #[test]
    fn test_always_succeed() {
        assert!(true);
    }

    #[test]
    fn test_input_exists() {
        assert!(fs::exists("input").expect("input: No such file or directory"));
    }

    #[test]
    fn test_input_contains_1991_integers() -> Result<(), Box<dyn std::error::Error>> {
        let input = fs::read_to_string("input")?;
        let lines = input.split("\n");
        let cooked: Vec<i32> = lines.filter_map(|line| line.parse::<i32>().ok()).collect();
        assert_eq!(1991, cooked.len());
        Ok(())
    }

    #[test]
    fn test_input_contains_500_distinct_integers() -> Result<(), Box<dyn std::error::Error>> {
        let input = fs::read_to_string("input")?;
        let lines = input.split("\n");
        let cooked: Vec<i32> = lines
            .filter_map(|line| line.parse::<i32>().ok())
            .unique()
            .collect();
        assert_eq!(500, cooked.len());
        Ok(())
    }
}
