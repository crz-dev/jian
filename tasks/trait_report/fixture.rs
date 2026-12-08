trait Named { fn label(self) -> String; }
struct User { name: String }
struct Team { name: String }
impl Named for User { fn label(self) -> String { format!("user:{}", self.name) } }
impl Named for Team { fn label(self) -> String { format!("team:{}", self.name) } }
fn show<T: Named>(x: T) -> String { x.label() }
fn main() { println!("{}", show(User { name: "ada".to_string() })); println!("{}", show(Team { name: "core".to_string() })); }