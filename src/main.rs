use rand::Rng;
use std::cmp::Ordering;
use std::io;

// start game
// generate the secret_number
// ask them to guess the number
// compare guess == secret_number
// if they lost, show crying emoji
// if they succeeded, show party emoji!
fn main() {
    println!("Welcome!\n Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {
        println!("Guess the number: ");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = guess.trim().parse().expect("Invalid or Empty guess");

        println!("You guessed: {guess}");
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        };

        println!("Preparing next turn!")
    }
}
