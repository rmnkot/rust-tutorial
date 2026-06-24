fn main() {
    // let user1 = User {
    //     username: String::from("Bill"),
    //     email: String::from("some_mail@example.com"),
    //     active: true,
    //     sign_in_count: 1,
    // };
    // println!("{}", user1.email);

    // let mut user2 = build_user(String::from("John"), String::from("mail@example.com"));
    // user2.active = true;
    // println!("{}", user2.active);

    // let updated_user = User {
    //     email: String::from("update_mail@example.com"),
    //     ..user1
    // };
    // println!(
    //     "name- {}, mail - {}",
    //     updated_user.username, updated_user.email
    // )

    // Tuple structs
    // let black_color = Color(0, 0, 0);
    // let starting_point = Point(0, 0, 0);
    // black_color.0;
    // let Point(x, y, z) = starting_point;
    // println!("{}, {}, {}", x, y, z);

    // Unit-like struct
    let subject = AlwaysEqual;
}

// struct User {
//     active: bool,
//     username: String,
//     email: String,
//     sign_in_count: u64,
// }

// fn build_user(username: String, email: String) -> User {
//     User {
//         username,
//         email,
//         active: true,
//         sign_in_count: 1,
//     }
// }

// struct Color(i32, i32, i32);
// struct Point(i32, i32, i32);

struct AlwaysEqual;
