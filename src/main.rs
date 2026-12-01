use adventofcode2026::day::Day;

fn main() {
    let day = 1;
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
}
