// FUNCTIONS
fn main() {
    another_function(5, 'h');
    let x = plus_one(3);
    println!("The value of the second x is {x}");
}

// We can name as many variables as we want using a ','
fn another_function(x: i32, letter: char) {
    println!("The value of x is: {x}{letter}");
}

// We have to specify the type of the number that's
// going to come out of the function
fn plus_one(x: i32) -> i32 {
    x + 1
}
