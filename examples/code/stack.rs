struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Stack { items: Vec::new() }
    }
    fn push(&mut self, x: T) {
        self.items.push(x);
    }
    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }
    fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

fn balanced(s: &str) -> bool {
    let mut st = Stack::new();
    for ch in s.chars() {
        match ch {
            '(' | '[' | '{' => st.push(ch),
            ')' | ']' | '}' => {
                let open = match st.pop() {
                    Some(c) => c,
                    None => return false,
                };
                let ok = matches!((open, ch), ('(', ')') | ('[', ']') | ('{', '}'));
                if !ok {
                    return false;
                }
            }
            _ => {}
        }
    }
    st.is_empty()
}

fn main() {
    for s in ["{[()]}", "([)]", "((", "a(b)c"] {
        println!("{s:<8} -> {}", balanced(s));
    }
}
