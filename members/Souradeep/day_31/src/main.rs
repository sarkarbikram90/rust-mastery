use std::fs::File;

fn main() {
    // Unrecoverable error: panic! macro
    /* panic!("crash and burn"); */

    let v = vec![1, 2, 3];
    v[99];

    let greeting_file_result = File::open("hello.txt");

    let greeting_file = match greeting_file_result {
        Ok(file) => file,
        Err(error) => panic!("Problem opening the file: {error:?}"),
    };

    println!("File opened successfully: {:?}", greeting_file);
}

// Recoverable error: Result enum
enum Result<T, E> {
    Ok(T),
    Err(E),
}
