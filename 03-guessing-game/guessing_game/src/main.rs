use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess, the number!");
    let secret_number = rand::thread_rng().gen_range(1..=1000);
    println!("please input.");
    loop {
        // vars are immutable by default. so mutability needs to be explicit
        // :: on a type is an *associated function*

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess) // & = reference. not a copy, same chunk of memory. immutable by default!
            .expect("Failed to readline again");
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("what about a number?");
                continue;
            }
        };

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("too small! try again."),
            Ordering::Greater => println!("too high! try again."),
            Ordering::Equal => {
                println!("you got it! secret number was: {secret_number}");
                break;
            }
        }
    }
}
