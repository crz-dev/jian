fn max_list(xs: &[i64]) -> i64 {
    *xs.iter().max().unwrap()
}

fn main() {
    println!("{}", max_list(&[-5, -2, -9]));
}
