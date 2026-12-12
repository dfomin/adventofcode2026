use adventofcode2026::day::Day;

fn main() {
    let mut day = 1;
    let input = adventofcode2026::read_input(day);
    let solver = adventofcode2026::day1::Day1::parse(&input);
    println!("Day {} part 1: {}", day, solver.part1());
    println!("Day {} part 2: {}", day, solver.part2());

    day = 2;
    let input = adventofcode2026::read_input(day);
    let solver = adventofcode2026::day2::Day2::parse(&input);
    println!("Day {} part 1: {}", day, solver.part1());
    println!("Day {} part 2: {}", day, solver.part2());

    day = 3;
    let input = adventofcode2026::read_input(day);
    let solver = adventofcode2026::day3::Day3::parse(&input);
    println!("Day {} part 1: {}", day, solver.part1());
    println!("Day {} part 2: {}", day, solver.part2());

    day = 4;
    let input = adventofcode2026::read_input(day);
    let solver = adventofcode2026::day4::Day4::parse(&input);
    println!("Day {} part 1: {}", day, solver.part1());
    println!("Day {} part 2: {}", day, solver.part2());

    day = 5;
    let input = adventofcode2026::read_input(day);
    let solver = adventofcode2026::day5::Day5::parse(&input);
    println!("Day {} part 1: {}", day, solver.part1());
    println!("Day {} part 2: {}", day, solver.part2());

    day = 6;
    let input = adventofcode2026::read_input(day);
    let solver = adventofcode2026::day6::Day6::parse(&input);
    println!("Day {} part 1: {}", day, solver.part1());
    println!("Day {} part 2: {}", day, solver.part2());

    day = 7;
    let input = adventofcode2026::read_input(day);
    let solver = adventofcode2026::day7::Day7::parse(&input);
    println!("Day {} part 1: {}", day, solver.part1());
    println!("Day {} part 2: {}", day, solver.part2());

    day = 8;
    let input = adventofcode2026::read_input(day);
    let solver = adventofcode2026::day8::Day8::parse(&input);
    println!("Day {} part 1: {}", day, solver.part1());
    println!("Day {} part 2: {}", day, solver.part2());

    day = 9;
    let input = adventofcode2026::read_input(day);
    let solver = adventofcode2026::day9::Day9::parse(&input);
    println!("Day {} part 1: {}", day, solver.part1());
    println!("Day {} part 2: {}", day, solver.part2());

    // day = 10;
    // let input = adventofcode2026::read_input(day);
    // let solver = adventofcode2026::day10::Day10::parse(&input);
    // println!("Day {} part 1: {}", day, solver.part1());
    // println!("Day {} part 2: {}", day, solver.part2());

    day = 11;
    let input = adventofcode2026::read_input(day);
    let solver = adventofcode2026::day11::Day11::parse(&input);
    println!("Day {} part 1: {}", day, solver.part1());
    println!("Day {} part 2: {}", day, solver.part2());

    day = 12;
    let input = adventofcode2026::read_input(day);
    let solver = adventofcode2026::day12::Day12::parse(&input);
    println!("Day {} part 1: {}", day, solver.part1());
    println!("Day {} part 2: {}", day, solver.part2());
}
