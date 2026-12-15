use std::cmp;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Point {
    Absolute {
        x: i32,
        y: i32,
    },
    Relative {
        relative_to: String,
        x_offset: i32,
        y_offset: i32,
    },
    Between {
        a: String,
        b: String,
    },
}

#[derive(Debug, PartialEq, Eq)]
struct ResolvedPoint {
    x: i32,
    y: i32,
}

impl TryFrom<Point> for ResolvedPoint {
    type Error = &'static str;
    fn try_from(p: Point) -> Result<Self, Self::Error> {
        match p {
            Point::Absolute { x, y } => Ok(Self { x, y }),
            _ => Err("Invalid Point"),
        }
    }
}

fn resolve(p: &Point, points: &HashMap<String, Point>) -> Option<ResolvedPoint> {
    match p {
        Point::Absolute { x: _, y: _ } => ResolvedPoint::try_from(p.clone()).ok(),
        Point::Relative {
            relative_to,
            x_offset,
            y_offset,
        } => {
            let relative = points.get(relative_to)?;
            let resolved_relative = resolve(relative, points)?;
            Some(ResolvedPoint {
                x: resolved_relative.x + x_offset,
                y: resolved_relative.y + y_offset,
            })
        }
        Point::Between { a, b } => {
            let a = points.get(a)?;
            let b = points.get(b)?;
            let resolved_a = resolve(a, points)?;
            let resolved_b = resolve(b, points)?;
            let x = cmp::min(resolved_a.x, resolved_b.x) + (resolved_a.x - resolved_b.x).abs() / 2;
            let y = cmp::min(resolved_a.y, resolved_b.y) + (resolved_a.y - resolved_b.y).abs() / 2;
            Some(ResolvedPoint { x, y })
        }
    }
}

fn get_point_map(input: &str) -> Result<HashMap<String, Point>, &'static str> {
    let mut points = HashMap::new();
    for line in input.lines() {
        let (name, p) = match line.split_whitespace().collect::<Vec<&str>>().as_slice() {
            [p, "is", "at", target] => {
                let (x, y) = target.split_once(",").ok_or("Error")?;
                (
                    p.to_string(),
                    Point::Absolute {
                        x: x.parse::<i32>().map_err(|_| "Invalid Integer")?,
                        y: y.parse::<i32>().map_err(|_| "Invalid Integer")?,
                    },
                )
            }
            [p, "is", offset, "from", target] => {
                let (x, y) = offset.split_once(",").ok_or("Error")?;
                (
                    p.to_string(),
                    Point::Relative {
                        relative_to: target.to_string(),
                        x_offset: x.parse::<i32>().map_err(|_| "Invalid Integer")?,
                        y_offset: y.parse::<i32>().map_err(|_| "Invalid Integer")?,
                    },
                )
            }
            [p, "is", "between", a, "and", b] => (
                p.to_string(),
                Point::Between {
                    a: a.to_string(),
                    b: b.to_string(),
                },
            ),
            _ => return Err("Invalid input"),
        };
        points.insert(name, p);
    }
    Ok(points)
}

fn read_input(filepath: &str) -> Result<HashMap<String, Point>, &'static str> {
    let input_str = std::fs::read_to_string(filepath).map_err(|_| "Unable to read file")?;
    get_point_map(&input_str)
}

fn main() {
    let points = read_input("input.txt").expect("Unable to create point map");
    let shovel = points.get("SHOVEL").expect("Unable to find SHOVEL");
    println!("Shovel: {:?}", shovel);
    let resolved_shovel = resolve(shovel, &points);
    println!("Shovel is located at: {:?}", resolved_shovel);
}

#[cfg(test)]
mod test {
    use super::{resolve, Point, ResolvedPoint};
    use std::collections::HashMap;

    #[test]
    fn test_resolve_identity() {
        let p = Point::Absolute { x: 0, y: 0 };
        let points = HashMap::new();
        let resolved = resolve(&p, &points).expect("Error resolving absolute point");
        assert_eq!(
            resolved,
            ResolvedPoint::try_from(p).expect("Conversion failed")
        );
    }

    #[test]
    fn test_resolve_relative_1() {
        let a = Point::Absolute { x: 0, y: 0 };
        let p = Point::Relative {
            relative_to: "A".to_string(),
            x_offset: 1,
            y_offset: 2,
        };
        let points = HashMap::from([("A".to_string(), a.clone()), ("B".to_string(), p.clone())]);
        let resolved = resolve(&p, &points).expect("Error resolving relative point");
        assert_eq!(resolved, ResolvedPoint { x: 1, y: 2 });
    }

    #[test]
    fn test_resolve_between() {
        let a = Point::Absolute { x: 0, y: 0 };
        let b = Point::Absolute { x: 2, y: 4 };
        let p = Point::Between {
            a: "A".to_string(),
            b: "B".to_string(),
        };
        let points = HashMap::from([
            ("A".to_string(), a.clone()),
            ("B".to_string(), b.clone()),
            ("C".to_string(), p.clone()),
        ]);
        let resolved = resolve(&p, &points).expect("Error resolving relative point");
        assert_eq!(resolved, ResolvedPoint { x: 1, y: 2 });
    }

    #[test]
    fn test_example_1() {
        let points = HashMap::from([
            ("A".to_string(), Point::Absolute { x: 10606, y: 13707 }),
            (
                "B".to_string(),
                Point::Relative {
                    relative_to: "A".to_string(),
                    x_offset: 17,
                    y_offset: -161,
                },
            ),
            (
                "C".to_string(),
                Point::Relative {
                    relative_to: "D".to_string(),
                    x_offset: -91,
                    y_offset: 60,
                },
            ),
            ("E".to_string(), Point::Absolute { x: 10379, y: 13888 }),
            (
                "G".to_string(),
                Point::Relative {
                    relative_to: "H".to_string(),
                    x_offset: 0,
                    y_offset: 0,
                },
            ),
            ("F".to_string(), Point::Absolute { x: 9960, y: 13817 }),
            (
                "D".to_string(),
                Point::Between {
                    a: "E".to_string(),
                    b: "B".to_string(),
                },
            ),
        ]);
        let shovel = Point::Between {
            a: "F".to_string(),
            b: "C".to_string(),
        };
        let resolved = resolve(&shovel, &points).expect("Unable to resolve point");
        assert_eq!(resolved, ResolvedPoint { x: 10185, y: 13797 });
    }
}
