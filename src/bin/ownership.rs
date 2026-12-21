fn main() {
    // Ownership :
    println!();
    let mut s = String::from("Un string");
    s.push_str(" + un autre");
    println!("s = {s}");

    let s1 = String::from("string 1");
    let s2 = s1;

    // println!("s1 = {s1}"); -> Err compilation :
    //      s1 et s2 pointe vers la même adresse donc si les 2 sont suprr
    //      séparement alors l'adresse du pointeur est libérée 2 fois
    println!("s2 = {s2}");

    takes_ownership(s2); // -> prend possession de s2 mais ne le rend pas
    // println!("s2 = {s2}"); -> Err compilation

    let s2 = String::from("string 2");
    let s3 = takes_ownership_and_give_back(s2); // la fonction utilise s2 et donne la possesion à s3

    use_value_with_no_onwership(&s3); // la fonctio utilise s3 et rend automatquement la possession à s3

    // Reference mutable :
    let mut s = String::from("hello");
    edit_ref(&mut s);
    {
        let _ = &mut s; // r1 peut être utilisé pour changer s donc un seul &mut par obj
    }
    {
        let _ = &s; // r2 peut être utilisé uniquement pour regarder s donc illimité en & mais imcopatible avec &mut
    }

    // Dangle :
    let s = dangle();
    println!("{s}");

    // Découpage :
    let s = String::from("Un string en morceau");

    let p1 = &s[..9];
    let p2 = &s[9..];
    let p3 = &s[..];
    println!("p1 = |{p1}|, p2 = |{p2}|, p3 = |{p3}|");

    let mut a = [0; 3];
    let s = display_array(&a);
    println!("{s}");

    let b = &mut a[..2];
    b[0] = 1;
    b[1] = 2;
    let s = display_array(&a);
    println!("{s}");
}

fn takes_ownership(_: String) {
    // fait un truc avec s
}

fn takes_ownership_and_give_back(s: String) -> String {
    // fait un truc avec s
    s
}

fn use_value_with_no_onwership(_: &String) {
    // fait un truc avec s
}

fn edit_ref(s: &mut String) {
    s.push_str(" edited");
}

fn dangle() -> String {
    let s = String::from("Dangle String");
    // &s -> pas possible, car hors portée une fois la fct finis
    s
}

fn display_array(a: &[i32]) -> String {
    let mut s = String::from("[");
    for (index, value) in a.iter().enumerate() {
        if index > 0 {
            s.push_str(", ");
        }
        s.push_str(&value.to_string());
    }
    s.push_str("]");
    s
}
