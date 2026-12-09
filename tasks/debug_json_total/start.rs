fn main() {
    let qtys = [2i64, 3, 5];
    let mut total = 0;
    let mut i = 0;
    while i < qtys.len() - 1 {
        total += qtys[i];
        i += 1;
    }
    println!("{}", total);
}
