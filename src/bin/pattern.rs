#[derive(Debug)]
enum Scenarios {
    S1(u32),
    S2(i32),
}

#[derive(Debug)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
    Gold,
}

// enum Option<T> {
//     Some(T),
//     None,
// }

fn main() {
    let u = 2.1;
    match u {
        i32 => println!("Test match with i32"),
        other => println!("Test match with other {other}"),
    }

    let a = 3u8;
    let b = Some(3u8); // -> type(b) = Option<u8>, value(b) = 3
    let b: Option<u8> = Option::None; // -> type(b) = Option<u8>, value(b) = None

    let cfg = Some(3u8);
    if let Some(cfg_value) = cfg {
        println!("The value used for config is {cfg_value}")
    } else {
        println!("The value used for config is None")
    }

    let input = Option::<u8>::None;
    let Some(input_value) = input else {
        println!("Input is none");
        return; // "let ... else" impose un return si else
        // Car input_value peut ne pas être instancié
    };

    // let input_value = match input {
    //     Some(value) => value,
    //     None => 0,
    // };
    //
    // Equivalent à :
    let input_value = input.unwrap_or(0);
}
