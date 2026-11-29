fn main() {
    // IF cond
    let number = 6;

    if number < 5 {
        println!("number is smaller than 5");
    } else if number < 7 {
        println!("number is between 5 and 7")
    } else {
        println!("number is bigger than 7");
    }

    let number = if number == 6 { 6 } else { 1 };
    println!("The number is: {number}");

    // LOOPs
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("The result is {result}");

    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            } else if remaining == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
        if count == 10 {
            break;
        }
    }
    println!("End count = {count}");
}
