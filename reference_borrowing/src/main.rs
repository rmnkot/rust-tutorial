fn main() {
    // let s1 = String::from("hello");
    // let len = calculate_length(&s1);
    // println!("The length of '{}' is {}.", s1, len);

    // let mut s = String::from("hello");
    // {
    //     let x = &mut s;
    //     println!("{}", x);
    // }
    // change(&mut s);

    // let reference_to_nothing = dangle();

    // Slice
    // let s = "value of";
    let s = String::from("value of");
    let word = first_word(&s);
    println!("Slice - {word}");

    let a = [1, 2, 3, 4, 5];
    let slice = &a[1..3];
    let g = &[2, 3];

    assert_eq!(slice, g);

    for el in slice {
        println!("El - {}", el)
    }
}

// fn calculate_length(str: &String) -> usize {
//     str.len()
// }

// fn change(s: &mut String) {
//     s.push_str("modification");
// }

// fn dangle() -> &String {
//     let s = String::from("hello");

//     &s
// }

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (idx, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..idx];
        }
    }
    &s[..]
}
