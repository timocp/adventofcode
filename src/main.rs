use crate::args::Args;
use std::io::{self, Read, Write};
use std::time::Instant;

mod args;
mod bfs;
mod compass;
mod dijkstra;
mod grid;
mod image;
mod numeric;
mod pixel_buffer;
mod pos;
mod union_find;

mod y2015;
mod y2016;
mod y2018;
mod y2019;
mod y2021;
mod y2025;
mod y2026;

struct Solver {
    year: u32,
    day: u32,
    run: fn(&str),
}

fn main() {
    let args = crate::args::parse();
    let Ok(args) = args else {
        eprintln!("Error: {}", args.err().unwrap());
        crate::args::exit_usage();
    };
    let solvers = all_solvers();

    match (args.year, args.day) {
        (Some(year), Some(day)) => {
            run(&solvers, year, day, &args);
        }
        (Some(year), None) => {
            let t0 = Instant::now();
            for day in 1..=25 {
                run(&solvers, year, day, &args);
            }
            println!(
                "{:>80}",
                format!("TOTAL: {:.2}s", t0.elapsed().as_secs_f64())
            );
        }
        (None, _) => {
            eprintln!("Usage: cargo run year [day]");
            std::process::exit(1);
        }
    }
}

fn must_extract_year(s: &str) -> u32 {
    s.strip_prefix("y").unwrap().parse().unwrap()
}

fn must_extract_day(s: &str) -> u32 {
    s.strip_prefix("day").unwrap().parse().unwrap()
}

macro_rules! solvers {
    ($year:tt $($day:tt),*) => {
        vec![$(
        {
            let year = must_extract_year(stringify!($year));
            let day = must_extract_day(stringify!($day));
            Solver {
                year,
                day,
                run: |input: &str| {
                    let year = must_extract_year(stringify!($year));
                    let day = must_extract_day(stringify!($day));
                    let t0 = Instant::now();
                    let input = $year::$day::parse_input(input);
                    measure(&format!("{} day {:02} part 1", year, day), t0, || {
                        $year::$day::part1(&input).to_string()
                    });
                    let t0 = Instant::now();
                    measure(&format!("{} day {:02} part 2", year, day), t0, || {
                        $year::$day::part2(&input).to_string()
                    });
                },
            }
        }
        ,)*]
    };
}

fn all_solvers() -> Vec<Solver> {
    vec![
        solvers!(y2015
            day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13,
            day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
        ),
        solvers!(y2016
            day01, day02, day03, day04, day05, day06, day07, day08
        ),
        solvers!(y2018
            day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13,
            day14, day15, day16
        ),
        solvers!(y2019
            day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13,
            day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
        ),
        solvers!(y2021
            day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13,
            day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
        ),
        solvers!(y2025
            day01, day02, day03, day04, day05, day06, day07, day08, day09
        ),
        solvers!(y2026 day01, day02, day03, day04, day05),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn run(solvers: &[Solver], year: u32, day: u32, args: &Args) {
    if let Some(solver) = solvers.iter().find(|s| s.year == year && s.day == day) {
        let filename = args
            .input
            .clone()
            .unwrap_or_else(|| format!("input/{year}/day{:02}.txt", day));
        if let Ok(input) = read_file(&filename) {
            if args.visualise {
                match (year, day) {
                    (2025, 9) => y2025::day09::visualise(&y2025::day09::parse_input(&input)),
                    _ => eprintln!("No visualiser for {year} day {day}"),
                }
            } else {
                (solver.run)(&input)
            }
        } else {
            eprintln!("{} day {:02}: Can't read {}", year, day, filename);
        }
    }
}

fn measure<F>(label: &str, t0: Instant, f: F)
where
    F: FnOnce() -> String,
{
    print!("{}: ", label);
    io::stdout().flush().unwrap();
    let result = f();
    println!(
        "{:53} {1:5.2}s",
        if result.contains('\n') {
            result.lines().next().unwrap()
        } else {
            &result
        },
        t0.elapsed().as_secs_f64()
    );
    if result.contains('\n') {
        for line in result.lines().skip(1) {
            println!("{:20}{}", "", line);
        }
    }
}

fn read_file(filename: &str) -> Result<String, std::io::Error> {
    let mut f = std::fs::File::open(filename)?;
    let mut input = String::new();
    f.read_to_string(&mut input)?;
    Ok(input)
}
