mod front_of_house;

// Separating modules into different files and bringing them into scope with `mod` statements
pub use crate::front_of_house::hosting;

// Bringing the `hosting` module into scope
/* use crate::front_of_house::hosting; */

// idiomatic way to use path: `use` statement to bring the function into scope
use crate::front_of_house::hosting::add_to_waitlist;

// Bringing the `HashMap` type into scope in an idiomatic way
use std::collections::HashMap;

// Providing new names with as keyword
use std::fmt::Result;
use std::io::Result as IoResult;

fn function1() -> Result {
    // --snip--
    Ok(())
}


fn function2() -> IoResult<()> {
    // --snip--
    Ok(())
}

// using the `hosting` module and its function in the `eat_at_restaurant` function
pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
}

// use std::cmp::Ordering;
// use std::io;

// use nested paths to bring multiple items into scope with a single use statement
// use std::{cmp::Ordering, io};


fn main() {
    eat_at_restaurant();
    let mut map = HashMap::new();
    map.insert(1, 2);
    function1();
    function2();
}
