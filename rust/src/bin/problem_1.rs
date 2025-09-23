use std::io;

fn multiples_sum(limit: u32) -> u32 {
    let mut current = 1;
    let mut sum = 0;

    while current < limit {
        if current % 3 == 0 || current % 5 == 0 {
            sum += current;
        }

        current += 1;
    }

    sum
}

fn main() {
    println!("Summing up multiples of 3 and 5.\nPlease specify a limit:");

    let mut limit = String::new();
    
    io::stdin()
        .read_line(&mut limit)
        .expect("Failed to read line");

    let limit: u32 = limit.trim().parse().expect("Please input a number!");

    let result = multiples_sum(limit);

    println!("The sum of multiples is: {result}");
}