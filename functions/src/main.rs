fn main() {
    // print_labeled_measurement(5, 'h');
    let y = {
        let a = 3;
        a * 2
    };
    println!("return value {y}");

    let res = get_five();
    println!("{res}");
}

// fn print_labeled_measurement(value: i32, unit_label: char) {
//     println!("The measurement is: {value}{unit_label}");
// }

fn get_five() -> u8 {
    return 5;
}
