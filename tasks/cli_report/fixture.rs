fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut region = String::new();
    let mut count: i64 = 0;
    let mut i = 0usize;
    while i < args.len() {
        if args[i] == "--region" {
            region = args[i + 1].clone();
        }
        if args[i] == "--count" {
            count = args[i + 1].parse().unwrap();
        }
        i += 1;
    }
    println!("region={}", region);
    println!("count={}", count);
    let mut total: i64 = 0;
    for n in 1..=count {
        total += n;
    }
    println!("total={}", total);
}
