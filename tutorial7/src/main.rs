use core::num;

fn main() {
    println!("Tutorial7 - Conditions and Control Flow");
    // let cond = 2 <= 2.2; // error : expected integer, found floating-point number

    // Compound 
    let cond = (5 as f32) <= 2.2; // false

    let cond2 = true && cond;
    println!("{}", cond); // false since 5 > 2.2
    println!("{}", cond2); // false since : true AND false = false

    println!("Negation");
    let cond2 = !(true && cond);
    println!("{}", cond2); // true

    println!("Conditional statements");
    println!("if and else");
    
    let number = 7;
    if number > 0 {
        println!("number {number} is positive!");
    }else {
        println!("number {number} is negative!");
    }

}
