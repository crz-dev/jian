#[derive(PartialEq)]
struct Account { name: String, balance: i64 }
impl Account {
    fn deposit(&mut self, n: i64) { self.balance += n; }
    fn withdraw(&mut self, n: i64) { self.balance -= n; }
}
fn main() {
    let mut a = Account { name: "ada".to_string(), balance: 10 };
    a.deposit(5); a.withdraw(3);
    println!("{}", a.name); println!("{}", a.balance);
    let b = Account { name: "ada".to_string(), balance: 12 };
    println!("{}", a == b);
}