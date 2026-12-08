fn main() {
    let words = vec!["rust", "jian", "go", "code"];
    let kept: Vec<&str> = words.into_iter().filter(|w| w.len() > 2).collect();
    println!("{:?}", kept);
}