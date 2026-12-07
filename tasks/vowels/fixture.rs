fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

fn count_vowels(s: &str) -> i64 {
    s.chars().filter(|c| is_vowel(*c)).count() as i64
}

fn main() {
    println!("{}", count_vowels("the quick brown fox jumps over the lazy dog"));
}
