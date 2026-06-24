use std::fmt::Display;

#[derive(Debug)]
struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        5
    }
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention please: {}", announcement);
        self.part
    }
}

fn main() {
    let string1 = String::from("abcd");
    let string2 = "xyz";

    let long = longest(string1.as_str(), &string2);
    println!("{long}");

    // Invalid example
    // let s1 = String::from("fsafs");
    // let res;
    // {
    //     let s2 = String::from("ss");
    //     res = longest(s1.as_str(), s2.as_str());
    // }
    // println!("The longest string is {}", res);

    // Lifetime struct
    const DELIMITER: &str = ".";
    let novel = String::new();
    // let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel
        .split(DELIMITER)
        .next()
        .expect(format!("Could not find a '{}'", DELIMITER).as_str());
    let i = ImportantExcerpt {
        part: first_sentence,
    };
    dbg!(i);

    let s: &'static str = "I have a static lifetime.";
}

fn longest<'a>(s1: &'a str, s2: &'a str) -> &'a str {
    if s1.len() > s2.len() {
        s1
    } else {
        s2
    }
}

fn first<'a>(x: &'a i8, y: &i8) -> &'a i8 {
    x
}

// Invalid
// fn l<'a>(x: &str, y: &str) -> &'a str {
//     let result = String::from("really long string");
//     result.as_str()
// }

fn longest_with_an_announcement<'a, T>(x: &'a str, y: &'a str, ann: T) -> &'a str
where
    T: Display,
{
    println!("Announcement! {}", ann);
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
