use std::io;

fn largest_prime_factor(mut number: u64) -> u64 {
  let mut max = 1;

  while number % 2 == 0 {
    max = 2;
    number /= 2;
  }

  let mut factor = 3;

  while factor * factor < number {
    while number % factor == 0 {
        max = factor;
        number /= factor;
    }

    factor += 2;
  }

  if number > 1 {
    max = number;
  }

  max
}

fn main() {
    println!("Finding the largest prime factor of a specified number.\nPlease specify a number:");

    let mut number = String::new();
    
    io::stdin()
        .read_line(&mut number)
        .expect("Failed to read line");

    let number: u64 = number.trim().parse().expect("Please input a number!");

    let result = largest_prime_factor(number);

    println!("The largest prime factor of {number} is {result}.");
}