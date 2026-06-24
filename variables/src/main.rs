fn main() {
    // let mut x = 5;
    // println!("Number is {x}");
    // x = 6;
    // println!("Number is {}", x);

    // const HOUR_IN_SECONDS: u32 = 60 * 60;

    // println!("Number of seconds in hour - {HOUR_IN_SECONDS}");

    // let x: u8 = 5;
    // let x: u8 = x + 1;
    // let result = 5.1 / 3.1;
    // println!("Result is {result}");

    // {
    //     let x: u8 = x * 2;
    //     println!("The value of x in the inner scope is: {x}");
    // }

    // println!("The value of x is: {x}");

    // Tuples
    let tuple = ('a', 10, 3.1);

    let (a, b, c) = tuple;
    println!("{}, {}, {}", a, b, c);
    // unused variable
    let _ch = tuple.0;

    // Arrays
    let a = [1, 2, 3, 4, 5];
    let _b = [3; 5];

    let c = a[4];

    println!("{c}");
}
