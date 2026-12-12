use std::collections::HashMap;

pub fn parse_input(input: &str) -> Vec<i32> {
    input.lines().map(|line| line.parse().unwrap()).collect()
}

pub fn part1(input: &[i32]) -> i32 {
    let mut count = HashMap::new();
    for i in input {
        *count.entry(i).or_insert(0) += 1;
    }
    let mut counts: Vec<_> = count.into_iter().collect();
    counts.sort_by_key(|a| std::cmp::Reverse(a.1));
    counts.iter().take(3).map(|&(i, _)| i).product()
}

pub fn part2(input: &[i32]) -> i32 {
    let mut count = HashMap::new();
    for i in input {
        *count.entry(i).or_insert(0) += 1;
    }
    let mut counts: Vec<_> = count.into_iter().collect();
    counts.sort_by_key(|a| a.1);
    counts.iter().take(3).map(|&(i, _)| i).product()
}

#[test]
fn test() {
    let test_input = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
    let input = parse_input(test_input);
    assert_eq!(186276, part1(&input));
    assert_eq!(193050, part2(&input));
}
