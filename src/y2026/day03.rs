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
    let mut squares = 0;

    for (i, nw) in input.points.iter().enumerate() {
        // for each potential nw corner, ne corners are subsequent points on the same row
        for ne in input
            .points
            .iter()
            .skip(i + 1)
            .take_while(|ne| ne.y == nw.y)
        {
            // square if the sw and se corners exist
            let length = ne.x - nw.x;
            let sw = nw.walk(Compass::South, length);
            let se = ne.walk(Compass::South, length);
            if *input.grid.get(sw) && *input.grid.get(se) {
                squares += 1;
            }
        }
    }
    squares
}

pub fn part2(_input: &Input) -> &str {
    "unimplemented"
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
}
