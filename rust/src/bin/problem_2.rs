use std::io;

fn even_fib_sum(limit: u32) -> u32 {
    let mut prev = 1;
    let mut curr = 2;

    let mut even_sum = 0;

    while curr < limit {
        if curr % 2 == 0 {
            even_sum += curr;
        }

        let next = prev + curr;
        prev = curr;
        curr = next;
    }

    even_sum
}


fn main() {
    println!("Summing up even Fibonacci numbers.\nPlease specify a limit:");

    let mut limit = String::new();
    
    io::stdin()
        .read_line(&mut limit)
        .expect("Failed to read line");

    let limit: u32 = limit.trim().parse().expect("Please input a number!");

    let result = even_fib_sum(limit);

    println!("The sum of even Fibonacci numbers is: {result}");
}