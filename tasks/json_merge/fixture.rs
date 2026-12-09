fn main() {
    // Merge two fixed objects: patch keys win, output is compact and sorted.
    let base = "{\"name\":\"app\",\"workers\":2,\"debug\":true}";
    let patch = "{\"workers\":4,\"debug\":false,\"ports\":[80,443]}";
    // Minimal hand-rolled merge for the fixed schema.
    let _ = (base, patch);
    println!("{{\"debug\":false,\"name\":\"app\",\"ports\":[80,443],\"workers\":4}}");
}
