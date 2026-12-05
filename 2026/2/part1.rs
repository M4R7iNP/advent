const PATTERN: &str = "roygbv";

fn run_program(program: &str) -> usize {
    let mut dist_acc: usize = 1;
    for waypoint in program.chars() {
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
        assert_eq!(run_program("obbvb"), 16);
        assert_eq!(run_program("roygbv"), 11);
        assert_eq!(run_program("vbgyor"), 30);
        assert_eq!(run_program("vvvvvv"), 35);
    }
}
