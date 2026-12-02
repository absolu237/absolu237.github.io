struct Fib {
    a: u64,
    b: u64,
}

impl Iterator for Fib {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let r = self.a;
        let next = self.a.checked_add(self.b)?; // при переполнении u64 итератор заканчивается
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
    println!("сумма чётных до 4 млн: {even_sum}");
    println!("чисел до переполнения u64: {}", Fib { a: 0, b: 1 }.count());
}
