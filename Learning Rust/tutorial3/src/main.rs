fn main() {
    let x = 4;
    println!("x is: {x}");
    let x = 5;
    println!("x is: {x}");
    println!("x is: {x}");


    // from immutable as default to mutable
    let mut y = 10;
    println!("y is: {y}");
    y = 5;
    println!("y is: {y}");
    

    // Name shadowing
    println!("Name Shadowing");
    let z = 4;
    println!("z is: {z}");

    {
        let z = 6;
        println!("z is: {z}");

        let z = z + 6;
        println!("z is: {z}");
    }

    let z = z + 1;
    println!("z is: {z}");


    println!("\nConstants");
    const SECONDS_IN_MINUTE: u32 = 60;
    println!("{SECONDS_IN_MINUTE}");

}
