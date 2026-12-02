use std::collections::BTreeMap;

fn main() {
    let text = "to be or not to be that is the question to be";
    let mut freq: BTreeMap<&str, u32> = BTreeMap::new();
    for word in text.split_whitespace() {
        *freq.entry(word).or_insert(0) += 1;
    }

    let mut pairs: Vec<(&str, u32)> = freq.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    for (word, n) in pairs.iter().take(3) {
        println!("{word:<10} {n}");
    }
}
