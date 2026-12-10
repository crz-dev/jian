=== file: calc.rs ===
pub fn add(a: i64, b: i64) -> i64 {
    a - b
}

pub fn mul(a: i64, b: i64) -> i64 {
    a * b
}

=== file: report.rs ===
use crate::calc::{add, mul};

pub fn line(a: i64, b: i64) -> i64 {
    add(a, b)
}

pub fn total(a: i64, b: i64) -> i64 {
    line(a, b) + mul(a, b)
}

=== file: main.rs ===
mod calc;
mod report;

fn main() {
    println!("{}", report::line(2, 3));
    println!("{}", report::total(2, 3));
}
