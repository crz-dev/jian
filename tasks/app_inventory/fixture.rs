=== file: model.rs ===
pub struct Item {
    pub name: &'static str,
    pub region: &'static str,
    pub qty: i64,
    pub price: i64,
}

pub fn line_total(it: &Item) -> i64 {
    it.qty * it.price
}

=== file: store.rs ===
use crate::model::Item;

pub fn load() -> Vec<Item> {
    vec![
        Item { name: "bolt", region: "east", qty: 12, price: 3 },
        Item { name: "nut", region: "west", qty: 5, price: 2 },
        Item { name: "gear", region: "east", qty: 4, price: 9 },
    ]
}

pub fn keep(xs: Vec<Item>) -> Vec<Item> {
    xs.into_iter()
        .filter(|it| it.region == "east" && it.qty >= 5)
        .collect()
}

=== file: main.rs ===
mod model;
mod store;

fn main() {
    let xs = store::keep(store::load());
    let mut lines: Vec<String> = Vec::new();
    let mut total = 0;
    for it in &xs {
        let lt = model::line_total(it);
        total += lt;
        lines.push(format!("{} {} {}", it.name, it.qty, lt));
    }
    lines.push(format!("total {}", total));
    let text = lines.join("\n");
    println!("{}", text);
    std::fs::write("report.txt", format!("{}\n", text)).unwrap();
}
