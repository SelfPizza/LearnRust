use std::arch::x86_64::_mm_pause;

fn main() {
    let mut v: Vec<i32> = Vec::new();
    let mut v = vec![1, 2, 3];
    println!("{v:?}");

    v.push(4);
    println!("{v:?}");

    let third: &i32 = &v[2];
    println!("The third element is {third}");

    let third: Option<&i32> = v.get(2);
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is no third element."),
    }

    if false {
        let does_not_exist = &v[100]; // -> panic !
    }
}
