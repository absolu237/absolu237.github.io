use std::f64::consts::PI;

trait Shape {
    fn name(&self) -> &str;
    fn area(&self) -> f64;
}

struct Circle(f64);
struct Rect {
    w: f64,
    h: f64,
}

impl Shape for Circle {
    fn name(&self) -> &str {
        "круг"
    }
    fn area(&self) -> f64 {
        PI * self.0 * self.0
    }
}

impl Shape for Rect {
    fn name(&self) -> &str {
        "прямоугольник"
    }
    fn area(&self) -> f64 {
        self.w * self.h
    }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Rect { w: 2.0, h: 3.5 })];
    for s in &shapes {
        println!("{:<14} {:>6.2}", s.name(), s.area());
    }
    let biggest = shapes
        .iter()
        .max_by(|a, b| a.area().total_cmp(&b.area()))
        .map(|s| s.name());
    println!("больше всех: {biggest:?}");
}
