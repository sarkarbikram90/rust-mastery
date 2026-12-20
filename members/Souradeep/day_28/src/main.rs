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
}

enum SpreadsheetCell {
    Int(i32),
    Float(f64),
    Text(String),
}
