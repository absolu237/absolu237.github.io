fn sieve(limit: usize) -> Vec<usize> {
    let mut is_prime = vec![true; limit + 1];
    is_prime[0] = false;
    if limit >= 1 {
        is_prime[1] = false;
    }
    let mut i = 2;
    while i * i <= limit {
        if is_prime[i] {
            for m in (i * i..=limit).step_by(i) {
                is_prime[m] = false;
            }
        }
        i += 1;
    }
    is_prime
        .iter()
        .enumerate()
        .filter_map(|(n, &p)| p.then_some(n))
        .collect()
}

fn main() {
    let primes = sieve(100);
    println!("до 100 найдено {} простых чисел", primes.len());
    println!("{:?}", &primes[..10]);
    println!("последнее: {:?}", primes.last());
}
