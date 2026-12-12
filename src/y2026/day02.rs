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
    let mut d = distance(0, *input.first().unwrap());
    for (a, b) in input.iter().zip(input.iter().skip(1)) {
        d += distance(*a, *b);
    }
    d
}

pub fn part2(input: &[u32]) -> u32 {
    // tally of each waypoint
    let mut waypoints = [0u32; 6];
    for &w in input {
        waypoints[w as usize] += 1;
    }

    let mut pos = 0;
    let mut d = 0;

    for w in [0, 5, 4, 3, 2, 1] {
        let count = waypoints[w as usize];
        if count > 0 {
            d += distance(pos, w) + 6 * (count - 1);
            pos = w;
        }
    }

    d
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

    assert_eq!(32, part2(&parse_input("rybryb")));
    assert_eq!(33, part2(&parse_input("vrvbvg")));
    assert_eq!(55, part2(&parse_input("groovyyoyo")));
    assert_eq!(103, part2(&parse_input("roygbvroygbvroygbv")));
}
