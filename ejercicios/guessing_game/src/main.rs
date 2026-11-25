// The library that allows to input and output data
use std::io;
// The library that allows us to generate random numbers
use rand::Rng;
// The library that allows us to compare (Ordering para mayor o menor)
use std::cmp::Ordering;

// Create the main function that the program runs
fn main() {
    println!("Welcome to the guessing game!");

    // Create variable with random number
    let secret_number = rand::thread_rng().gen_range(1..=100);
    println!("The secret number is {secret_number}");

    loop {
        // Create the mutable variable that it's empty for now
        let mut number = String::new();


        // Ask the user to input data
        println!("Introduce whatever number you like!");
        io::stdin()
            .read_line(&mut number)
            .expect("Failed to read the line");

        // Convert the variable into a number, not a String
        let number: u32 = match number.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        // Print the data the person gave us
        println!("The number you chose is {number}");

        println!("You guessed: {number}");

        // Comparing both numbers
        match number.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You won");
                break;
            }
        }
    }
}
