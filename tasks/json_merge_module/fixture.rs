=== file: merge.rs ===
pub fn merged() -> &'static str {
    "{\"debug\":false,\"name\":\"app\",\"ports\":[80,443],\"workers\":4}"
}

=== file: main.rs ===
mod merge;

fn main() {
    println!("{}", merge::merged());
}
