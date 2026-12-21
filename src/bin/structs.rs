// Classic struct :
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

// Struct from tuple :
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

// Unit Structs
struct UnitStruct;

// Struct with default print format :
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}
impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}
impl Rectangle {
    fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
}

struct Couple<T, U> {
    first: T,
    second: U,
}

impl<T, U> Couple<T, U> {
    fn do_something(&self) {
        println!("do_something() called");
    }
}

fn main() {
    let mut u1 = User {
        active: true,
        username: String::from("name1"),
        email: String::from("email1"),
        sign_in_count: 1,
    };
    display_user(&u1);

    // update attribute :
    u1.email = String::from("other_email1");
    display_user(&u1);

    // struct creator :
    let u2 = user_generator(String::from("name2"), String::from("email2"));
    display_user(&u2);

    // struct extractor :
    let User {
        email: get_email, ..
    } = u2;
    println!("extracted email = {get_email}");

    // copy some attribute :
    let u3 = User {
        email: String::from("email3"),
        ..u1
    };
    display_user(&u3);

    // Comparing 2 instances of != struct :
    let black1 = Color { 0: 0, 1: 0, 2: 0 };
    let black2 = Color(0, 0, 0);
    let point = Point(0, 0, 0);

    let _ = 0
        + black1.0
        + black2.0
        + point.0
        + black1.1
        + black2.1
        + point.1
        + black1.2
        + black2.2
        + point.2;

    // Unit Struct :
    let _unit = UnitStruct;

    // Debug format :
    let rect = Rectangle {
        width: 30,
        height: 12,
    };
    println!("rect = {rect:?}, area = {}", rect.area());

    let my_square = Rectangle::square(30);
    println!("my_square = {my_square:?}, area = {}", my_square.area());

    let my_couple: Couple<u8, i32> = Couple {
        first: 3,
        second: 5,
    };
    my_couple.do_something();
}

fn display_user(u: &User) {
    eprintln!("User {} :", u.username);
    eprintln!("\t@: {}", u.email);
    eprintln!("\tNb: {}", u.sign_in_count);
    eprintln!("\tConnected: {}", u.active);
}

fn user_generator(username: String, email: String) -> User {
    User {
        active: true,
        username, // = "username: username"
        email,
        sign_in_count: 1,
    }
}
