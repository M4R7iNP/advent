use std::collections::HashMap;

const PATTERN: &str = "roygbv";

// sort program into least efficient path
fn lolsort(program: &str) -> String {
    let custom_alphabet = "rvbgyo";
    let rank: HashMap<char, usize> = custom_alphabet
        .chars()
        .enumerate()
        .map(|(idx, ch)| (ch, idx))
        .collect();
    let mut sorted = program
        .chars()
        .collect::<Vec<_>>();
        sorted.sort_by_key(|&ch| rank.get(&ch).unwrap());
    return sorted.into_iter().collect::<String>();
}

fn run_program(program: &str) -> usize {
    let new_program = lolsort(program);
    let mut dist_acc: usize = 1;
    for waypoint in new_program.chars() {
        while PATTERN.chars().nth(dist_acc % PATTERN.len()).unwrap() != waypoint {
            dist_acc += 1;
        }
        // force advance once
        dist_acc += 1;
    }
    return dist_acc - 1; // without extra advance at the end
}

pub fn main() {
    let mut program = String::new();
    std::io::stdin().read_line(&mut program).unwrap();
    program = program.trim().to_string();
    let distance: usize = run_program(program.as_str());
    println!("Distance traveled: {}", distance);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_run_program() {
        assert_eq!(run_program("rybryb"), 32);
        assert_eq!(run_program("vrvbvg"), 33);
        assert_eq!(run_program("groovyyoyo"), 55);
        assert_eq!(run_program("roygbvroygbvroygbv"), 103);
    }
}
