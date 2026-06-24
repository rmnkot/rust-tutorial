// fn main() {
//     let number = 5;

//     if number < 5 {
//         println!("Condition was met");
//     } else if number == 5 {
//         println!("Exception");
//     } else {
//         println!("Condition was not met")
//     }
// }

fn main() {
    let condition = true;
    let number = if condition { 5 } else { 6 };

    println!("The value of number is: {number}");
}
