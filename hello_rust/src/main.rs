fn main() {
    let mut x = 5;
    println!("Before: {}", x);
    x = 10;
    println!("After: {}", x);

    let age = 25;
    let _2first_name = "John";
    let _2player2 = "Liam";

    println!("{}", age);
    println!("{}", _2first_name);
    println!("{}", _2player2);

    let age: i32 = 20;               // integer
    let price: f64 = 19.99;          // decimal
    let is_student: bool = true;     // true or false
    let initial: char = 'D';        // one character
    let greeting: &str = "Hello";   // borrowed text
    let name: String = String::from("Darryll"); // owned text

    println!("{} is {} years old.", name, age);
    println!("{greeting}, student: {is_student}, initial: {initial}, price: {price}");

    let total = 7;
    let count = 2;

    print!("Without casting: {}", total / count); // integer division

    let average = total as f64 / count as f64; // casting to float
    println!("\nWith casting: {}", average);

    

}
