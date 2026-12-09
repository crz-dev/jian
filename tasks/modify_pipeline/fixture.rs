fn main() {
    let words = vec!["rust", "xuan", "go", "code"];
    let kept: Vec<String> = words.into_iter().filter(|w| w.len() > 3).map(|w| w.to_uppercase()).collect();
    println!("{:?}", kept);
}