#[derive(Clone)]
struct Sale {
    region: &'static str,
    amount: i64,
}

fn main() {
    let xs = [
        Sale { region: "west", amount: 30 },
        Sale { region: "east", amount: 20 },
        Sale { region: "north", amount: 30 },
        Sale { region: "east", amount: 35 },
        Sale { region: "west", amount: 42 },
    ];
    let mut m: std::collections::BTreeMap<&str, i64> = std::collections::BTreeMap::new();
    for s in &xs {
        *m.entry(s.region).or_insert(0) += s.amount;
    }
    for (k, v) in &m {
        println!("{}:{}", k, v);
    }
}
