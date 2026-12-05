use adventofcode2026::day::Day;

fn main() {
    let mut day = 1;
    let input = adventofcode2026::read_input(day);
    println!(
        "Day {} part 1: {}",
        day,
        adventofcode2026::day1::Day1::parse(&input).part1()
    );
    println!(
        "Day {} part 2: {}",
        day,
        adventofcode2026::day1::Day1::parse(&input).part2()
    );

    day = 2;
    let input = adventofcode2026::read_input(day);
    println!(
        "Day {} part 1: {}",
        day,
        adventofcode2026::day2::Day2::parse(&input).part1()
    );
    println!(
        "Day {} part 2: {}",
        day,
        adventofcode2026::day2::Day2::parse(&input).part2()
    );

    day = 3;
    let input = adventofcode2026::read_input(day);
    println!(
        "Day {} part 1: {}",
        day,
        adventofcode2026::day3::Day3::parse(&input).part1()
    );
    println!(
        "Day {} part 2: {}",
        day,
        adventofcode2026::day3::Day3::parse(&input).part2()
    );

    day = 4;
    let input = adventofcode2026::read_input(day);
    println!(
        "Day {} part 1: {}",
        day,
        adventofcode2026::day4::Day4::parse(&input).part1()
    );
    println!(
        "Day {} part 2: {}",
        day,
        adventofcode2026::day4::Day4::parse(&input).part2()
    );

    day = 5;
    let input = adventofcode2026::read_input(day);
    println!(
        "Day {} part 1: {}",
        day,
        adventofcode2026::day5::Day5::parse(&input).part1()
    );
    println!(
        "Day {} part 2: {}",
        day,
        adventofcode2026::day5::Day5::parse(&input).part2()
    );
}
