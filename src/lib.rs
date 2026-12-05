
#[macro_use]
extern crate tracing;

pub mod _2024;
pub mod _2026;
pub mod utils;

#[rustfmt::skip]
macro_rules! day_to_number {
    (one) => { 1 }; (two) => { 2 }; (three) => { 3 }; (four) => { 4 }; (five) => { 5 }; (six) => { 6 };
    (seven) => { 7 }; (eight) => { 8 }; (nine) => { 9 }; (ten) => { 10 }; (eleven) => { 11 }; (twelve) => { 12 };
    (thirteen) => { 13 }; (fourteen) => { 14 }; (fifteen) => { 15 }; (sixteen) => { 16 }; (seventeen) => { 17 }; (eighteen) => { 18 };
    (nineteen) => { 19 }; (twenty) => { 20 }; (twenty_one) => { 21 }; (twenty_two) => { 22 }; (twenty_three) => { 23 }; (twenty_four) => { 24 };
    (twenty_five) => { 25 }; (twenty_six) => { 26 }; (twenty_seven) => { 27 }; (twenty_eight) => { 28 }; (twenty_nine) => { 29 }; (thirty) => { 30 };
    (thirty_one) => { 31 };
}

pub(crate) use day_to_number;

#[macro_export]
macro_rules! export_days {
    ($($day: ident $(: P1 == $p1_exp: expr)? $(, P2 == $p2_exp: expr )?)*) => {
        $(pub mod $day;)*

        pub const ALL_DAYS: &[u8] = &[$($crate::day_to_number!($day),)*];

        pub fn run(days: Vec<u8>) -> eyre::Result<()> {
            use eyre::WrapErr as _;

            for day in days {
                match day {
                    $(_ if day == $crate::day_to_number!($day) => {
                        let year = module_path!().split("::").nth(1).unwrap().trim_start_matches('_');
                        let path = format!("inputs/{year}/{day}.txt");
                        let input = &std::fs::read(&path).wrap_err_with(|| format!("Failed to read file \"{path}\""))?;

                        if input.is_empty() {
                            error!(target: "advent_of_code_rust", "[Year {year}] [Day {day}] Input file is empty. Skipping!");
                            continue;
                        } else if std::str::from_utf8(input).is_err() {
                            error!(target: "advent_of_code_rust", "[Year {year}] [Day {day}] Input file must be valid UTF-8. Skipping!");
                            continue;
                        }/* else if input[input.len() - 1] != b'\n' {
                            error!(target: "advent_of_code_rust", "[Year {year}] [Day {day}] Input file must end with a trailing newline. Skipping!");
                            continue;
                        }*/

                        let p1_expected: Option<i64> = None $(.or(Some(($p1_exp) as i64)))?;
                        $crate::report(year, day, 1, p1_expected, || $day::part_1(input));

                        let p2_expected: Option<i64> = None $(.or(Some(($p2_exp) as i64)))?;
                        $crate::report(year, day, 2, p2_expected, || $day::part_2(input));
                    })*

                    _ => return Err(eyre::Report::msg("day hasn't been implemented")),
                }

                eprintln!();
            }

            Ok(())
        }
    };
}

/// Runs one part, logs the result, and benchmarks it once it matches the expected answer.
pub fn report(year: &str, day: u8, part: u8, expected: Option<i64>, solve: impl Fn() -> i64) {
    let result = solve();

    match expected {
        Some(exp) if result == exp => {
            info!(target: "advent_of_code_rust", "[Year {year}] [Day {day}] Part {part}: {result} == {exp}");
            debug!(target: "advent_of_code_rust", "{}", easybench::bench(&solve));
        }
        Some(exp) => {
            warn!(target: "advent_of_code_rust", "[Year {year}] [Day {day}] Part {part}: {result} != {exp}");
        }
        None => {
            info!(target: "advent_of_code_rust", "[Year {year}] [Day {day}] Part {part}: {result} (no expected answer yet)");
        }
    }
}
