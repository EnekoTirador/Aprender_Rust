fn main() {
    // =================
    //      INTEGERS
    // =================

    // Create a variable and shadow it
    let x = 5;
    let x = x + 1;

    // Create an inner bracket
    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    // Print the value that's previous to the bracket
    println!("The value of x is {x}");

    // Create a number with unsigned 8 means 0-2⁸-1 = 255 max
    let number: u8 = 255;

    println!("The number is: {number}");


    // =================
    //     FLOATING
    // =================

    let x = 2.0; // f64

    let y: f32 = 3.0; // f32


    // =================
    //       MATHS
    // =================

    // addition
    let sum = 5 + 10;

    // subtraction
    let difference = 95.5 - 4.3;

    // multiplication
    let product = 4 * 30;

    // division
    let quotient = 56.7 / 32.2;
    let truncated = -5 / 3; // Results in -1

    // remainder
    let remainder = 43 % 5;

    // =================
    //     BOOLEANS
    // =================

    let c = 'z';
    let z: char = 'ℤ';
    let heart_eyed_cat = '😻';
}
