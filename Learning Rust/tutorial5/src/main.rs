use std::io;

fn main() {
    println!("Tutorial 5");
    println!("Console Input");

    let mut input = String::new();
    
    io::stdin().read_line(&mut input).expect("Failed to read line");
    println!("User input: {}", input);
}
