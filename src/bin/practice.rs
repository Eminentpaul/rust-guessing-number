#![allow(unused)]

use std::io;
use rand::Rng;
use std::cmp::Ordering;


fn main(){
    println!("Guess the number between 10 and 50");


    let secret = rand::thread_rng().gen_range(10..=50);

    let mut chance = 5;

    loop {
        println!("Input your guess: ");

        let mut guess = String::new();

        io::stdin().read_line(&mut guess).expect("Failed to Read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue
        };


        if chance == 1 {
            break;
        } else {
            match guess.cmp(&secret) {
            Ordering::Equal => {
                println!("You win");
                break;
            },
            Ordering::Greater => println!("Too Big!"),
            Ordering::Less => println!("Too Small")
        }
        }

        chance -= 1;

        println!("You have {} chances remaining", chance);
        
    }
}