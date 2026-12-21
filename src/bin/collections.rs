use std::arch::x86_64::_mm_pause;

fn main() {
    let mut v: Vec<i32> = Vec::new();
    let mut v = vec![1, 2, 3];
    println!("{v:?}");

    v.push(4);
    println!("{v:?}");
}
