fn main() {
    let s = "  the quick brown fox  ";
    let words: Vec<&str> = s.trim().split(' ').collect();
    println!("{}", words.len());
    let longest = words.iter().map(|w| w.len()).max().unwrap_or(0);
    println!("{}", longest);
}
