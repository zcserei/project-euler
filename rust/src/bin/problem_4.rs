fn is_palindrome(number: u64) -> bool {
    let str = number.to_string();
    str == str.chars().rev().collect::<String>()
}

fn main () {
    let mut max = 0;

    for i in 100..=999 {
        for j in 100..=999 {
            if is_palindrome(i*j) && i*j > max {
                max = i*j;
            }
        }
    }

    println!("Max: {max}")
}