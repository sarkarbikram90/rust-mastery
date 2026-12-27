use std::collections::HashMap;

fn main() {
    // indexing into a vector
    let v = vec![1, 2, 3, 4, 5];

    let third: &i32 = &v[2];
    println!("The third element is {}", third);

    let third: Option<&i32> = v.get(2);
    match third {
        Some(third) => println!("The third element is {}", third),
        None => println!("There is no third element."),
    }

    // this will not compile because we are trying to borrow `v` as mutable while it is already borrowed as immutable
    /* let mut v = vec![1, 2, 3, 4, 5];
    let first = &v[0];

    v.push(6);
    println!("The first element is: {}", first); */

    // iteration over a vector
    let v = vec![100, 32, 57];
    for i in &v {
        println!("{}", i);  
    }

    // mutable iteration over a vector
    let mut v = vec![100, 32, 57];
    for i in &mut v {
        *i += 50;
    }
    println!("The updated vector is: {:?}", v);

    // using an enum to store multiple types in a vector
    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];
    for cell in row {
        match cell {
            SpreadsheetCell::Int(i) => println!("Integer: {}", i),
            SpreadsheetCell::Float(f) => println!("Float: {}", f),
            SpreadsheetCell::Text(s) => println!("Text: {}", s),
        }
    }

    // using a HashMap to store key-value pairs
    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    let team_name = String::from("Blue");
    let score = scores.get(&team_name).copied().unwrap_or(0);
    println!("Score for {}: {}", team_name, score);

    for (key, value) in &scores {
        println!("{}: {}", key, value);
    }

    // Managing ownership when inserting into a HashMap
    let field_name = String::from("Favorite color");
    let field_value = String::from("Blue");

    let mut map = HashMap::new();
    map.insert(field_name, field_value);

    // Updating a value in a HashMap
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    println!("scrores: {:?}", scores);

    let text = "hello world wonderful world";
    let mut map = HashMap::new();

    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }
    println!("Word counts: {:?}", map);

    // Using the entry API to insert a value if the key does not exist
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);

    scores.entry(String::from("Yellow")).or_insert(50);
    scores.entry(String::from("Blue")).or_insert(50);

    println!("Scores: {:?}", scores);
}

enum SpreadsheetCell {
    Int(i32),
    Float(f64),
    Text(String),
}
