fn sum_to(n: i64) -> i64 {
    let mut total = 0;
    for i in 1..n {
        total += i;
    }
    total
}

fn main() {
    println!("{}", sum_to(100));
}
