use std::io;

fn main() {
    // Print line with return :
    println!("Hello, world!\n");

    // Variable Types :
    let mut x = 1; // value can changed
    x = x + 1;

    println!("new value of x = {x}");
    let y = 2; // value cannot change
    println!("old value of y = {y}");
    let y = 3; // new var linked to y symbol
    println!("new value of y = {y}");
    println!("computedd value of x*y = {}", x * y);

    let i = 12;
    let mut j = i;
    j += 9;
    println!("j = {}", j);

    // Input :
    if false {
        println!("Choose an input : ");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
    }

    // Shadowing variable (here y) :
    println!("\nvalue of y before shadowing : {y}");
    {
        let y = 4;
        println!("value of y while shadowing : {y}");
    }
    println!("value of y after shadowing : {y}");

    // Type conversion :
    let w: i32 = "42".parse().expect("Not convertible");

    // Value Overflow :
    if false {
        let mut n: i8 = i8::MIN;
        n -= 1; // -> panick OR compile err

        let mut n: i8 = i8::MAX;
        n += 1; // -> panick OR compile err
    }

    // Memory size
    let size: usize = std::mem::size_of::<usize>();
    println!("size of usize = {size} bytes");

    // Tuples :
    println!();
    let tup = (500, 6.4, true);
    println!("first elem of tup = {}", tup.0);
    let index = 3;

    match index {
        0 => println!("{}", tup.0),
        1 => println!("{}", tup.1),
        2 => println!("{}", tup.2),
        _ => {}
    }

    // Array :
    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    println!("arr[{index}] = {}", arr[index]);

    // Functions :
    println!();
    no_input_no_output();
    no_output(3);
    println!("no_input() = {}", no_input());
    println!("plus_one(3) = {}", input_and_output(3));

    let expression = {
        let output = 3;
        output + 1 // value assigned
    };
    println!("expression = {expression}");

    // if :
    let number = 7;

    if number < 3
    /* has to be a bool */
    {
        println!("if condition was true");
    } else if number > 6 {
        println!("else if condition was true")
    } else {
        println!("else condition was true");
    }

    // loop :
    let mut counter = 0;

    println!("strat loop");
    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };
    println!("loop result = {result}");

    let mut counter = 0;
    'big_loop: loop {
        counter += 1;
        if counter < 10 {
            continue 'big_loop;
        }
        println!("big loop : {counter} >= 10");
        'nested_loop: loop {
            counter -= 1;
            if counter == 0 {
                break 'big_loop;
            }
        }
    }

    // while :
    let mut counter = 0;
    while counter < 10 {
        counter += 1;
        if counter > 5 {
            break;
        }
    }
    println!("while counter = {counter}");

    // for :
    for x in arr {
        println!("arr has {x}");
    }

    for number in (1..4).rev() {
        println!("count down {number}");
    }
}

fn no_input_no_output() {
    println!("no_input_no_output");
}

fn no_output(x: i32) {
    println!("no_output({x})");
}

fn no_input() -> i32 {
    5
}

fn input_and_output(x: i32) -> i32 {
    x + 1
}
