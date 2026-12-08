use std::collections::BTreeMap;
fn main() {
    let words = "the cat and the dog and the bird".split(' ');
    let mut counts: BTreeMap<&str, i64> = BTreeMap::new();
    for word in words { *counts.entry(word).or_insert(0) += 1; }
    for (word, count) in counts { println!("{}:{}", word, count); }
}