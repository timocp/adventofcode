pub fn parse_input(input: &str) -> Vec<u32> {
    input
        .lines()
        .next()
        .unwrap()
        .chars()
        .map(waypoint)
        .collect()
}

pub fn part1(input: &[u32]) -> u32 {
    let mut d2 = distance(0, *input.first().unwrap());
    for (a, b) in input.iter().zip(input.iter().skip(1)) {
        d2 += distance(*a, *b);
    }
    d2
}

pub fn part2(_input: &[u32]) -> &str {
    "unimplemented"
}

fn waypoint(c: char) -> u32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unknown waypoint: {}", c),
    }
}

// waypoints are in a cycle of length 6
fn distance(a: u32, b: u32) -> u32 {
    (b + 5 - a) % 6 + 1
}

#[test]
fn test() {
    assert_eq!(16, part1(&parse_input("obbvb")));
    assert_eq!(11, part1(&parse_input("roygbv")));
    assert_eq!(30, part1(&parse_input("vbgyor")));
    assert_eq!(35, part1(&parse_input("vvvvvv")));
}
