use crate::compass::Compass;
use crate::grid::Grid;
use crate::pos::Pos;

pub struct Input {
    points: Vec<Pos>,
    grid: Grid<bool>,
}

pub fn parse_input(input: &str) -> Input {
    let mut points = vec![];
    let grid = Grid::from_input_by(input, false, |p, c| {
        if c == '#' {
            points.push(p);
            true
        } else {
            false
        }
    });
    Input { points, grid }
}

pub fn part1(input: &Input) -> usize {
    input
        .points
        .iter()
        .enumerate()
        .map(|(i, nw)| {
            input
                .points
                .iter()
                .skip(i + 1)
                .take_while(|ne| ne.y == nw.y)
                .filter(|ne| {
                    // square if all corners exist
                    // nw--ne
                    // |    |
                    // sw--se
                    let length = ne.x - nw.x;
                    let sw = nw.walk(Compass::South, length);
                    let se = ne.walk(Compass::South, length);
                    *input.grid.get(sw) && *input.grid.get(se)
                })
                .count()
        })
        .sum()
}

pub fn part2(input: &Input) -> usize {
    part1(input)
        + input
            .points
            .iter()
            .enumerate()
            .map(|(i, top)| {
                input
                    .points
                    .iter()
                    .skip(i + 1)
                    .filter(|right| {
                        // square if all corners exist
                        //       top
                        //      /   \
                        //  left     right
                        //      \   /
                        //      bottom
                        right.x > top.x && right.y > top.y && {
                            let dx = right.x - top.x;
                            let dy = right.y - top.y;
                            let left = Pos {
                                x: top.x - dy,
                                y: top.y + dx,
                            };
                            let bottom = Pos {
                                x: right.x - dy,
                                y: right.y + dx,
                            };
                            *input.grid.get(left) && *input.grid.get(bottom)
                        }
                    })
                    .count()
            })
            .sum::<usize>()
}

#[test]
fn test() {
    let examples = vec![
        (1, "#...#\n.....\n.....\n.....\n#...#\n"),
        (1, ".#..#\n.....\n.....\n.#..#\n.....\n"),
        (1, ".....\n.....\n.##..\n.##..\n.....\n"),
        (1, "#.###\n.##.#\n##.##\n.#.#.\n.##.#\n"),
        (2, "#..#\n.##.\n.##.\n#..#\n"),
        (2, "#...#\n.....\n..#.#\n.....\n#.#.#\n"),
        (
            2,
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n",
        ),
        (2, ".##..\n.##.#\n.....\n#.##.\n..##.\n"),
        (5, "#.#.#\n.....\n#.#.#\n.....\n#.#.#\n"),
        (30, "#####\n#####\n#####\n#####\n#####\n"),
    ];

    for (expected, input) in examples {
        assert_eq!(expected, part1(&parse_input(input)));
    }

    let examples = vec![
        (1, "#...#\n.....\n.....\n.....\n#...#\n"),
        (1, ".#...\n....#\n.....\n#....\n...#.\n"),
        (1, "..#..\n.....\n#...#\n.....\n..#..\n"),
        (
            1,
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n",
        ),
        (
            6,
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n",
        ),
        (
            6,
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n",
        ),
        (5, "#.###\n.##.#\n##.##\n.#.#.\n.##.#\n"),
        (
            196,
            "#######\n#######\n#######\n#######\n#######\n#######\n#######\n",
        ),
    ];

    for (expected, input) in examples {
        assert_eq!(expected, part2(&parse_input(input)));
    }
}
