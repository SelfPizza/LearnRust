// enum Result<T, E> {
//     Ok(T),
//     Err(E),
// }

use std::fs::File;

fn main() {
    let i_want_a_crash = false;
    if i_want_a_crash {
        panic!("crash and burn")
    }

    let open_hello = File::open("hello.txt");

}