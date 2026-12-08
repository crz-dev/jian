fn main() {
    let s = "  jian and rust  ";
    let t = s.trim();
    println!("{}", t);
    println!("{}", t.to_uppercase());
    println!("{}", t.split(' ').collect::<Vec<_>>().join("-"));
    println!("{:?}", "a\nb\nc".lines().collect::<Vec<_>>());
    println!("{}", "=".repeat(3));
    println!("{}", &t[0..4]);
    println!("lang:{t}");
}