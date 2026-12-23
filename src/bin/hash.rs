// https://doc.rust-lang.org/stable/book/ch08-03-hash-maps.html

use std::collections::HashMap;

fn main() {
    let mut score = HashMap::new();
    let team_blue = String::from("Team Blue");
    let team_yellow = String::from("Team Yellow");

    score.insert(team_blue, 10);
    score.insert(team_yellow.clone(), 67);
    // now team_blue is out of scope
    println!("{team_yellow}");

    let my_team = String::from("Team Blue");
    let my_score = score
        .get(&my_team)
        .copied()
        .unwrap_or(0);

    println!("my score in {my_score}");

    for (key, value) in &score {
        println!("{key}: {value}")
    }

    let team_green = String::from("Team Green");
    score.insert(team_green.clone(), 69);
    score.insert(team_green.clone(), 96); // new value for key team_green
    println!("{score:#?}");
    
    score.entry(team_green.clone()).or_insert(107); // no change
    score.entry(String::from("Team Red")).or_insert(48);
    println!("{score:#?}");
    
    let text = "hello world wonderful world!";
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }
    println!("{map:#?}");
}
