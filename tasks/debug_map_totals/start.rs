use std::collections::BTreeMap;
fn main() {
    let mut scores = BTreeMap::new();
    scores.insert("a", 2); scores.insert("b", 3); scores.insert("c", 5);
    let mut total = 0;
    for (_key, _value) in scores { total += 1; }
    println!("{}", total);
}