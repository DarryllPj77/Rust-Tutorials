use std::io::{self, Write};

fn main() {
    let mut name = String::new();

    print!("What is your name? ");
    io::stdout().flush().expect("Failed to flush");

    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read input");

    println!("Hello, {}!", name.trim());
}