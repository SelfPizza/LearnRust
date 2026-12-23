fn main() {
    // Definition vecteur :
    let mut v: Vec<i32> = Vec::new();
    println!("{v:?}");
    let mut v = vec![1, 2, 3];
    println!("{v:?}");

    v.push(4);
    println!("{v:?}");

    // Accès element vecteur :
    let third: &i32 = &v[2];
    println!("The third element is {third}");

    // let does_not_exist = &v[100]; // -> panic :
    // thread 'main' (9720) panicked at src\bin\vecteurs:21:32:
    // index out of bounds: the len is 4 but the index is 100

    let third: Option<&i32> = v.get(2);
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is no third element."),
    }

    let third: Option<&i32> = v.get(100);
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is no third element."),
    }

    // Accès element après modification :
    let mut v = vec![1, 2, 3, 4, 5];
    let first = &v[0];
    println!("The first element is {first}");
    v.push(6); // first n'est plus accessible

    // loop in vec :
    let v = vec![100, 32, 57];
    println!("v=");
    for i in &v {
        println!("\t{i}");
    }

    let mut v = vec![100, 32, 57];
    for i in &mut v {
        *i += 10;
    }
    println!("{v:?}");

    // vecteur avec des types différents :
    #[derive(Debug)]
    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }

    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];
    for r_ in &row {
        println!("{:?}", r_);
    }

    // String, &str, &str[..]
    let mots: [&str; 3] = ["a", "b", "c"];
    let letter = mots.get(0);
    match letter {
        Some(value) => println!("{value}"),
        None => (),
    }

    let letter = mots
        .get(3)
        .copied()
        .unwrap_or(" ");

    
    let letter = mots
        .get(3)
        .copied()
        .expect("Error fetching letter");

}
