use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

use adventofcode2026::{day::Day, read_input};

macro_rules! bench_days {
    ($($day:literal),+ $(,)?) => {
        pastey::paste! {
            $(
                fn [<bench_day $day>](c: &mut Criterion) {
                    use adventofcode2026::[<day $day>]::[<Day $day>] as Solution;

                    // Read the file once, outside the timed loop
                    let input = read_input($day);
                    let mut group = c.benchmark_group(concat!("day", $day));

                    group.bench_function("parse", |b| {
                        b.iter(|| Solution::parse(black_box(&input)))
                    });
                    group.bench_function("part1", |b| {
                        b.iter(|| Solution::parse(black_box(&input)).part1())
                    });
                    group.bench_function("part2", |b| {
                        b.iter(|| Solution::parse(black_box(&input)).part2())
                    });

                    group.finish();
                }
            )+

            criterion_group!(benches, $([<bench_day $day>]),+);
        }
    };
}

bench_days!(1, 2, 3, 4, 5, 6, 7, 8);

criterion_main!(benches);
