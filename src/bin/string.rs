fn main() {
    let string1 = String::from("Hello");
    // let letter = &string1[0]; -> ne marche pas par sécurité
    let letter = &string1[0..1];
    println!("{letter}");
}
