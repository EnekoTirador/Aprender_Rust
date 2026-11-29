// Different exercises done to practice chapter 1-3
use std::io;

fn temperatures(x: f64) -> f64 {
    x * 9.0 / 5.0 + 32.0
}

fn main() {
    // ===================================================
    // Convert temperatures between Fahrenheit and Celsius
    // ===================================================
    // Create variable empty
    let mut celsius = String::new();

    // Ask for the string
    println!("Introduce a value for Celsius:");
    io::stdin()
        .read_line(&mut celsius)
        .expect("Couldn't read the input");

    // Convert it into float
    let celsius: f64 = celsius.trim().parse()
        .expect("You have to put a valid number (-128 and 127)");

    // Print both
    let fahr = temperatures(celsius);
    println!("{celsius}ºC => {fahr}ºF");
    println!("");

    // =======================
    // SHOW FIBONACCI SUQUENCE
    // =======================
    // Create variable

}
