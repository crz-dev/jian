fn sum_list(xs: &[i64]) -> i64 {
    xs.iter().sum()
}

fn max_list(xs: &[i64]) -> i64 {
    *xs.iter().max().unwrap()
}

fn main() {
    let xs = [4, 8, 15, 16, 23, 42];
    println!("{}", sum_list(&xs));
    println!("{}", max_list(&xs));
}
