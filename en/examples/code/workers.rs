use std::sync::mpsc;
use std::thread;

fn is_prime(n: u32) -> bool {
    n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
}

fn main() {
    let (tx, rx) = mpsc::channel();
    let ranges = [(1, 2500), (2501, 5000), (5001, 7500), (7501, 10_000)];

    for (id, (from, to)) in ranges.into_iter().enumerate() {
        let tx = tx.clone();
        thread::spawn(move || {
            let count = (from..=to).filter(|&n| is_prime(n)).count();
            tx.send((id, count)).unwrap();
        });
    }
    drop(tx);

    let mut results: Vec<(usize, usize)> = rx.iter().collect();
    results.sort();
    for (id, count) in &results {
        println!("thread {id}: {count}");
    }
    println!("total primes up to 10000: {}", results.iter().map(|r| r.1).sum::<usize>());
}
