use std::collections::BTreeMap;
fn main() {
    let mut scores = BTreeMap::new();
    scores.insert("a", 2); scores.insert("b", 3); scores.insert("c", 5);
    let total: i64 = scores.values().sum();
    println!("{}", total);
}