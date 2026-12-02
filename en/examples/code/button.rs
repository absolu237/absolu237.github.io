#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Released,
    Pressing(u8),
    Pressed,
    Releasing(u8),
}

const THRESHOLD: u8 = 3;

fn step(state: State, raw_pressed: bool) -> State {
    use State::*;
    match (state, raw_pressed) {
        (Released, true) => Pressing(1),
        (Released, false) => Released,
        (Pressing(n), true) if n + 1 >= THRESHOLD => Pressed,
        (Pressing(n), true) => Pressing(n + 1),
        (Pressing(_), false) => Released, // bounce: start over
        (Pressed, true) => Pressed,
        (Pressed, false) => Releasing(1),
        (Releasing(n), false) if n + 1 >= THRESHOLD => Released,
        (Releasing(n), false) => Releasing(n + 1),
        (Releasing(_), true) => Pressed,
    }
}

fn main() {
    // a simulated bouncing signal: 1 = pressed
    let samples = [0, 1, 0, 1, 1, 1, 1, 0, 1, 0, 0, 0];
    let mut s = State::Released;
    for raw in samples {
        s = step(s, raw == 1);
        println!("input {raw} -> {s:?}");
    }
}
