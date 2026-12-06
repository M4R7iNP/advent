use std::io::{self, BufReader, Read};

pub fn main() {
    let chars = BufReader::new(io::stdin())
        .bytes()
        .map_while(Result::ok)
        .map(|b| b as char);

    let squares = find_squares(find_points(chars));
    println!("Found {} squares", squares.len());
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Point {
    x: isize,
    y: isize,
}

fn find_points(input: impl Iterator<Item = char>) -> Vec<Point> {
    let mut points = vec![];
    let mut x = 0;
    let mut y = 0;
    for c in input {
        match c {
            '#' => {
                points.push(Point { x, y });
            }
            '.' => {}
            '\n' => {
                y += 1;
                x = 0;
                continue;
            }
            _ => {}
        }
        x += 1;
    }

    points
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Square {
    corners: [Point; 4],
}

fn find_squares(points: Vec<Point>) -> Vec<Square> {
    let mut squares = vec![];
    for i in 0..points.len() {
        let p1 = &points[i];
        for j in i + 1..points.len() {
            let p2 = &points[j];
            let dist_x = p2.x - p1.x;
            let dist_y = p2.y - p1.y;
            let p3 = Point {
                x: p2.x - dist_y,
                y: p2.y + dist_x,
            };
            let p4 = Point {
                x: p3.x - dist_x,
                y: p3.y - dist_y,
            };
            // println!("Checking points: p1: ({}, {}), p2: ({}, {}), p3: ({}, {}), p4: ({}, {})", p1.x, p1.y, p2.x, p2.y, p3.x, p3.y, p4.x, p4.y);
            if points.contains(&p3) && points.contains(&p4) {
                let mut corners = [p1.clone(), p2.clone(), p3.clone(), p4.clone()];
                corners.sort();
                let square = Square {
                    corners,
                };
                if !squares.contains(&square) {
                    squares.push(square);
                }
            }
        }
    }
    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        let string = r#"#...#
.....
.....
.....
#...#"#;

        let points = find_points(string.chars());
        assert_eq!(points.len(), 4);
        assert_eq!(points[0], Point { x: 0, y: 0 });
        assert_eq!(points[1], Point { x: 4, y: 0 });
        assert_eq!(points[2], Point { x: 0, y: 4 });
        assert_eq!(points[3], Point { x: 4, y: 4 });
        let squares = find_squares(points);
        assert_eq!(squares.len(), 1);
    }

    #[test]
    fn test2() {
        let string = r#"
.#...
....#
.....
#....
...#.
"#.trim();

        let points = find_points(string.chars());
        assert_eq!(points.len(), 4);
        let squares = find_squares(points);
        assert_eq!(squares.len(), 1);
    }

    #[test]
    fn test3() {
        let string = r#"
#..#
.##.
.##.
#..#
"#
        .trim();

        let points = find_points(string.chars());
        assert_eq!(points.len(), 8);
        let squares = find_squares(points);
        assert_eq!(squares.len(), 2);
    }

    #[test]
    fn test4() {
        let string = r#"
#...#
.....
..#.#
.....
#.#.#
"#
        .trim();

        let points = find_points(string.chars());
        assert_eq!(points.len(), 7);
        let squares = find_squares(points);
        assert_eq!(squares.len(), 2);
    }

    #[test]
    fn test5() {
        let string = r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#
        .trim();

        let squares = find_squares(find_points(string.chars()));
        assert_eq!(squares.len(), 5);
    }

    #[test]
    fn test6() {
        let string = r#"
#######
#######
#######
#######
#######
#######
#######
"#
        .trim();

        let squares = find_squares(find_points(string.chars()));
        assert_eq!(squares.len(), 196);
    }


    #[test]
    fn test7() {
        let string = r#"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"#
        .trim();

        let points = find_points(string.chars());
        assert_eq!(points.len(), 9);
        let squares = find_squares(points);
        assert_eq!(squares.len(), 6);
    }
}
