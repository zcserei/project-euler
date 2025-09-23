use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Summing up multiples of 3 and 5.\nPlease specify a limit:");

    let mut limit = String::new();
    let mut sum = 0;
    
    io::stdin()
        .read_line(&mut limit)
        .expect("Failed to read line");

    let limit: u32 = limit.trim().parse.expect("Please input a number!");

    loop {

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}