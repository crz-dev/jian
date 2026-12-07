fn sum_to(n: i64) -> i64 {
    (1..=n).sum()
}

fn main() {
    println!("{}", sum_to(100));
}
