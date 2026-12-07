fn max_list(xs: &[i64]) -> i64 {
    let mut best = 0;
    for x in xs {
        if *x > best {
            best = *x;
        }
    }
    best
}

fn main() {
    println!("{}", max_list(&[-5, -2, -9]));
}
