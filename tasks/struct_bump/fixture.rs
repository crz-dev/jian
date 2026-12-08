struct Counter {
    hits: i64,
    score: i64,
}

fn main() {
    let mut c = Counter { hits: 2, score: 10 };
    c.hits += 3;
    c.score *= 2;
    println!("{}", c.hits);
    println!("{}", c.score);
}
