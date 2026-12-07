#[derive(Clone, Copy)]
struct Order {
    price: i64,
    qty: i64,
}

fn merge(a: Order, b: Order) -> Order {
    Order {
        price: a.price + b.price,
        qty: a.qty + b.qty,
    }
}

fn main() {
    let a = Order { price: 120, qty: 2 };
    let b = Order { price: 80, qty: 3 };
    let c = merge(a, b);
    println!("{}", c.price * c.qty);
}
