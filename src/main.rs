// use core::num;
use std::io;
use rand::Rng;

fn main() {
    let secret_number = rand::rng().random_range(1..=100);

    for _  in 1..=8 {
        println!("Guess the number!");
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        // println!("You guessed: {guess}");
        
        let guess: i64 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue
        };

        if guess == secret_number {
            println!("Correct!");
        } else if guess < secret_number {
            println!("bigger");
        } else {
            println!("smaller");
        }
    }
    
}