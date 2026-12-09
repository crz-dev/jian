use std::fs;

fn main() {
    fs::write("scores.txt", "ada 12\ngrace 7\nlin 20\n").unwrap();
    let text = fs::read_to_string("scores.txt").unwrap();
    let mut total: i64 = 0;
    let mut top = String::new();
    let mut best: i64 = 0;
    for line in text.trim().lines() {
        let parts: Vec<&str> = line.split(' ').collect();
        let name = parts[0];
        let score: i64 = parts[1].parse().unwrap();
        total += score;
        if score > best {
            best = score;
            top = name.to_string();
        }
        println!("{}={}", name, score);
    }
    println!("total={}", total);
    println!("top={}", top);
}
