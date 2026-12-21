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

fn main() {
    let s1 = Scenarios::S1(5);
    let s2 = Scenarios::S2(5);

    let u = (1, 2.0, String::from("a"));
    let opt = Option::Some(u);

    let value = match Coin::Gold {
        Coin::Penny => {
            println!("Test match with penny!");
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
        other => {
            println!("No Match !");
            dbg!(other);
            0
        }
    };
    println!("value = {}", value);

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
}
