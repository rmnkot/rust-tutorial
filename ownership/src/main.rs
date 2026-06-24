fn main() {
    // let c = 'c';
    // let s = "hello";
    // let mut t = String::new();
    // let w = String::from("text");

    // t.push_str(s);
    // println!("{c} & {s} & {t} & {w}");

    // let s = String::from("hello");
    // takes_ownership(s);
    // let x = 5;
    // makes_copy(x);
    // println!("{x}")

    // let s1 = gives_ownership();
    // let s2 = String::from("hello");
    // let s3 = takes_and_gives_back(s2);
    // println!("{}, {}", s1, s3);

    // Return multiple values
    let s1 = String::from("hello");
    let (s2, len) = calculate_length(s1);
    println!("The length of '{}' is {}.", s2, len);
}

// fn takes_ownership(val: String) {
//     println!("{val}");
// }
// fn makes_copy(val: u8) {
//     println!("{val}");
// }

// fn gives_ownership() -> String {
//     let some_string = String::from("yours");
//     return some_string;
// }
// fn takes_and_gives_back(str_val: String) -> String {
//     str_val
// }

fn calculate_length(str: String) -> (String, usize) {
    let length = str.len();
    (str, length)
}
