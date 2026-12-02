fn c_to_f(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn main() {
    println!("{:>6} | {:>7}", "°C", "°F");
    println!("{:-<6}-+-{:-<7}", "", "");
    for c in (-20..=40).step_by(20) {
        let c = c as f64;
        println!("{:>6.1} | {:>7.1}", c, c_to_f(c));
    }
}
