fn main() {
    let xs = vec![5, 2, 8, 1, 9, 3];
    let evens: Vec<i64> = xs.iter().copied().filter(|x| x % 2 == 0).collect();
    println!("{:?}", evens);
    println!("{:?}", evens.iter().map(|x| x * 2).collect::<Vec<_>>());
    println!("{}", xs.iter().sum::<i64>());
    let mut sorted = xs.clone(); sorted.sort_by(|a, b| b.cmp(a));
    println!("{:?}", sorted);
    println!("{}", xs.iter().position(|x| *x > 7).unwrap() as i64);
    println!("{}", xs.iter().position(|x| *x == 8).unwrap() as i64);
}