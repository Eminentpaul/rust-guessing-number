#![allow(unused)]

use std::io;
use rand::Rng;
use std::cmp::Ordering;

fn main(){
    println!("Guess number between 5 and 25!");

    let secret_value = rand::thread_rng().gen_range(5..=25);

    let mut chances = 5;

    loop {
        println!("Enter your guessing number: ");

        let mut guess = String::new();

        io::stdin().read_line(&mut guess).expect("Failed to read input");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue
        };


        
            match guess.cmp(&secret_value) {
                Ordering::Equal => {
                    println!("Congratulation! You Won!");
                    break;
                },
                Ordering::Greater => println!("Input too Big!"),
                Ordering::Less => println!("Input too Small!")
            }
        

        chances -= 1;

        if chances == 1 {
            println!("You Loss, Try Again!");
            break;
        }

        println!("You have {} chances remaining", chances);

        
    }
}