struct Fib {
    a: u64,
    b: u64,
}

impl Iterator for Fib {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let r = self.a;
        let next = self.a.checked_add(self.b)?; // the iterator ends when u64 would overflow
        self.a = self.b;
        self.b = next;
        Some(r)
    }
}

fn main() {
    let first: Vec<u64> = Fib { a: 0, b: 1 }.take(10).collect();
    println!("{first:?}");

    let even_sum: u64 = Fib { a: 0, b: 1 }
        .take_while(|&x| x < 4_000_000)
        .filter(|x| x % 2 == 0)
        .sum();
    println!("sum of the even ones below 4 million: {even_sum}");
    println!("numbers before u64 overflows: {}", Fib { a: 0, b: 1 }.count());
}
