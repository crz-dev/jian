fn total(xs: &[i64]) -> i64 {
    xs.iter().sum()
}

fn biggest(xs: &[i64]) -> i64 {
    *xs.iter().max().unwrap()
}

fn main() {
    let xs = [3i64, 1, 4, 1, 5];
    println!("{}", total(&xs));
    println!("{}", biggest(&xs));
}
