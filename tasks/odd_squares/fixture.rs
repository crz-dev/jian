fn main() {
    let out: Vec<i64> = (1..=10).filter(|x| x % 2 == 1).map(|x| x * x).collect();
    println!("{:?}", out);
}
