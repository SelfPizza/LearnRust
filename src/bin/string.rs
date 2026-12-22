fn main() {
    let string1 = String::from("Hello");
    // let letter = &string1[0]; -> ne marche pas par sécurité
    let letter = &string1[0..1];
    println!("{letter}");

    let string1 = "Зд".to_string();
    println!("string = {string1}");

    let mut index = 0;
    for c in "Зд".chars() {
        println!("char {index} = {c}");
        index += 1;
    }

    let mut index = 0;
    for b in "Зд".bytes() {
        println!("byte {index} = {b}");
        index += 1;
    }
}
