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
    println!("value = {}", value);}