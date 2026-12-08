fn value_or<T>(o: Option<T>, d: T) -> T { match o { Some(x) => x, None => d } }
fn main() {
    let a: Option<i64> = Some(7);
    println!("{}", value_or(a, 0));
    println!("{}", value_or(None::<i64>, 9));
    let b: Option<String> = Some("x".to_string());
    println!("{}", value_or(b, "?".to_string()));
}