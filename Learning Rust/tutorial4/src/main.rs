fn main() {
    println!("Tutorial 4");

    let tup: (i32, bool, char) = (1,true,'s');

    let x = tup.2;
    println!("{x}");

    println!("Trying to mutate tup1");

    let mut tup1: (i32, bool, char) = (1, false, 'c');

    println!("First value of tup1:");
    println!("{}", tup1.1);

    println!("Mutated values of tup1:");
    tup1 = (10, true, 's');

    let t = tup1.1;
    println!("{t}");

    println!("Array Sample Practice");
    let mut arr = [1,2,3,4,5,6,7,8,9,10];
    arr[4] = 100;

    println!("Array: {}", arr[4]);

    println!("Array assigned with no value");

    let arr1: [i32; 2] = [1,2];
    println!("{:?}", arr1);

    /*let mut arr2: [i32;5] = []; expected an array with a size of 5, found one with a size of 0
    println!("{}", arr[4]);*/

    // cannot change the data type from i32 to u8
    let c: u8 = 4;
    let y: i32 = c.into();
    println!("c:{}, y:{}", c, y);
    println!("y:{}", y);
    
}
