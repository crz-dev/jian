enum Order { New, Paid(i64), Shipped(i64) }
fn label(o: Order) -> String {
    match o { Order::New => "new".to_string(), Order::Paid(n) => format!("paid:{n}"), Order::Shipped(n) => format!("shipped:{n}") }
}
fn main() { println!("{}", label(Order::New)); println!("{}", label(Order::Paid(20))); println!("{}", label(Order::Shipped(5))); }