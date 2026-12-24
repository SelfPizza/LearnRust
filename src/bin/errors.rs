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

    let result_open_hello = File::open("hello.txt");

    let file = match File::open("hello.txt") {
        Ok(file) => file,
        Err(err) => panic!("failed to open hello.txt : {err}"),
    };
}
