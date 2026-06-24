use std::{thread, time::Duration};

mod refs_owners;

#[derive(Debug, Copy, Clone)]
enum ShirtColor {
    Red,
    Blue,
}

struct Inventory {
    shirts: Vec<ShirtColor>,
}

impl Inventory {
    fn giveaway(&self, user_preference: Option<ShirtColor>) -> ShirtColor {
        user_preference.unwrap_or_else(|| self.most_stocked())
    }

    fn most_stocked(&self) -> ShirtColor {
        let mut num_red = 0;
        let mut num_blue = 0;

        for color in &self.shirts {
            match color {
                ShirtColor::Red => num_red += 1,
                ShirtColor::Blue => num_blue += 1,
            }
        }
        if num_red > num_blue {
            ShirtColor::Red
        } else {
            ShirtColor::Blue
        }
    }
}

fn main() {
    let store = Inventory {
        shirts: vec![ShirtColor::Blue, ShirtColor::Red, ShirtColor::Blue],
    };

    let user_pref1 = Some(ShirtColor::Red);
    let giveaway1 = store.giveaway(user_pref1);
    println!(
        "The user with preference {:?} gets {:?}",
        user_pref1, giveaway1
    );

    let user_pref2 = None;
    let giveaway2 = store.giveaway(user_pref2);
    println!(
        "The user with preference {:?} gets {:?}",
        user_pref2, giveaway2
    );

    let expensive_closure = |num: u32| -> u32 {
        println!("calculating slowly...");
        thread::sleep(Duration::from_secs(2));
        num
    };

    let example_closure = |x| x;
    let s = example_closure(String::from("hello"));

    refs_owners::immutable_ref();
    refs_owners::mut_ref();
    refs_owners::move_ref();

    // let yml = fs::read_to_string("test.yml").unwrap();
    // for line in yml.lines() {
    //     println!("Line: {line}");
    // }

    // let formula1 = " 1 + 1 ";
    // let formula2 = " 5 + (4 / 2) ";
    // parse(formula1);
}

// fn parse(string: &str) {
//     // let mut functions: &str;
//     let expressions = string.match_indices(pat)
//     let mat: Vec<(usize, &str)> = string.match_indices(&['-', '+'][..]).collect();
//     let str_without_spaces = string.replace(' ', "");
//     let tokens: Vec<&str> = str_without_spaces.split(&['-', '+'][..]).collect();
//     println!("{:?}", mat);
//     println!("{:?}", tokens);
// }
