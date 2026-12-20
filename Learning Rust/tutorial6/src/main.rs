use std::io;

fn main() {
    println!("Tutorial6 6 - Arithmetic and Type Casting");

    println!("Arithmetic Operations");
    let x:u8 = 3;
    let y:u8 = 7;
    let sum: u8 = y + x;
    let dif: u8 = y - x;
    let div: u8 = y / x;
    let mud: u8 = y % x;
    let mul: u8 = y * x;
    println!("x = {x}");
    println!("y = {y}");
    println!("Sum: {sum}");
    println!("Difference: {dif}");
    println!("Division: {div}");
    println!("Module: {mud}");
    println!("Multiplication: {mul}\n");

    println!("Type Casting & Conversion");
    let x1= 255.0f32;
    let y1 = 10.0f32;

    let z1 = x1 % y1;
    println!("{z1}");

    let x2 = 127_000_f64;
    let y2 = 10_f64;

    let z2 = x2 / y2;
    println!("{z2}");

    let x2 = 127_000 as i64;
    let y2 = 10_f64 as i64;

    let z2 = x2 / y2;
    println!("{z2}");

    println!("\nConversion");
    let x2 = 1_00 as i64;
    let y2 = 10_i32;

    let z2 = x2 as i32 * y2;
    println!("{z2}");

    let x3 = 1_00 as f32;
    let y3 = 5_i32;

    let z3 = x3 as i32 * y3;
    println!("{z3}");

    println!("\nConverting String to Integer");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("expected to read line");

    let int_input:i64 = input.trim().parse().unwrap();

    println!("{}", int_input + 2);
    println!("Hotdog")
}
