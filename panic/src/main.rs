use core::num;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};

fn main() {
    // panic!("Crash and burn");
    // let v = vec![1, 2, 3];
    // v[99];

    // let greeting_file_result = File::open("hello.txt");

    // let greeting_file = match greeting_file_result {
    //     Ok(file) => file,
    //     Err(error) => match error.kind() {
    //         ErrorKind::NotFound => match File::create("hello.txt") {
    //             Ok(created_file) => created_file,
    //             Err(e) => panic!("Problem creating the file: {:?}", e),
    //         },
    //         other_error => {
    //             panic!("Problem opening the file: {:?}", other_error);
    //         }
    //     },
    // };

    // Unwrap shortcut
    // let greeting_file = File::open("hello.txt").unwrap();

    // Expect shortcut
    // let greeting_file = File::open("hello.txt").expect("No hello.txt file found");
}

// fn read_username_from_file() -> Result<String, io::Error> {
//     let username_file_result = File::open("hello,txt");

//     let mut username_file = match username_file_result {
//         Ok(file) => file,
//         Err(e) => return Err(e),
//     };

//     let mut username = String::new();

//     match username_file.read_to_string(&mut username) {
//         Ok(_) => Ok(username),
//         Err(e) => Err(e),
//     }
// }

// A Shortcut for Propagating Errors: the ? Operator
// fn read_username_from_file() -> Result<String, io::Error> {
//     let mut username_file = File::open("hello,txt")?;
//     let mut username = String::new();
//     username_file.read_to_string(&mut username)?;
//     Ok(username)
// }

// Shorten with chaining
// fn read_username_from_file() -> Result<String, io::Error> {
//     let mut username = String::new();
//     File::open("hello.txt")?.read_to_string(&mut username)?;
//     Ok(username)
// }

// Shorten with fs::read_to_string
fn read_username_from_file() -> Result<String, io::Error> {
    fs::read_to_string("hello.txt")
}

fn last_char_of_first_line(text: &str) -> Option<char> {
    text.lines().next()?.chars().last()
}
