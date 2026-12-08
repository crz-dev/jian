fn parse_positive(s: &str) -> Result<i64, String> {
    let n: i64 = s.parse().unwrap_or(0);
    if n > 0 { Ok(n) } else { Err(format!("bad {s}")) }
}
fn doubled(s: &str) -> Result<i64, String> { Ok(parse_positive(s)? * 2) }
fn main() {
    for s in ["3", "-1", "oops"] {
        match doubled(s) {
            Ok(n) => println!("ok {n}"),
            Err(_) => println!("skip {s}"),
        }
    }
}