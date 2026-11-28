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

    let _x = 2.0; // f64

    let _y: f32 = 3.0; // f32


    // =================
    //       MATHS
    // =================

    // addition
    let _sum = 5 + 10;

    // subtraction
    let _difference = 95.5 - 4.3;

    // multiplication
    let _product = 4 * 30;

    // division
    let _quotient = 56.7 / 32.2;
    let _truncated = -5 / 3; // Results in -1

    // remainder
    let _remainder = 43 % 5;

    // =================
    //   SPECIAL CHAR
    // =================

    let _c = 'z';
    let _z: char = 'ℤ';
    let _heart_eyed_cat = '😻';

    // =================
    //       TUPLE
    // =================

    let tup: (i32, f64, u8) = (500, 6.4, 1);

    let position1 = tup.0;
    println!("The value of position 1 is: {position1}");

    let (x, y, z) = tup;
    println!("The value of x is: {x}");
    println!("The value of y is: {y}");
    println!("The value of z is: {z}");

    // =================
    //       ARRAY
    // =================

    let months = ["January", "February", "March", "April", "May", "June", "July",
    "August", "September", "October", "November", "Decemeber"];

    let first = months[0];

    println!("The first one: {first}");
}
