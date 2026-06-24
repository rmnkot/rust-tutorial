// #[derive(Debug, Clone)]
// struct TestStruct {
//     a: i32,
// }

#[derive(Debug)]
enum SpreadsheetCell {
    Int(i32),
    Float(f64),
    Text(String),
}

fn main() {
    // let v: Vec<i32> = Vec::new();
    // println!("{:?}", v);

    // let v1 = vec![1, 2, 3];
    // println!("{:?}", v1);

    // let mut v2 = Vec::new();
    // v2.push(5);
    // v2.push(6);
    // println!("{:?}", v2);

    // let v3 = vec![1, 2, 3, 4, 5];
    // let third = &v3[2];
    // println!("The third element is {third}");

    // let third: Option<&i32> = v3.get(2);

    // match third {
    //     None => println!("There is no third element."),
    //     Some(el) => println!("The third element is {el}"),
    // }

    // let s1 = TestStruct { a: 5 };
    // let s2 = TestStruct { a: 2 };

    // let mut v = vec![s1, s2];
    // // let mut v = vec![1, 2];
    // let first = v[0].clone();
    // // v.push(6);
    // v.push(TestStruct { a: 15 });
    // println!("The first element is: {:?}", first);
    // println!("The list is: {:?}", v);

    let arr = vec![100, 32, 57];
    for i in &arr {
        println!("{i}");
    }

    let mut v = vec![100, 32, 57];
    for i in &mut v {
        *i += 50;
    }
    println!("V {:?}", v);

    let arr = vec![
        SpreadsheetCell::Int(5),
        SpreadsheetCell::Float(0.5),
        SpreadsheetCell::Text(String::from("text")),
    ];

    for i in &arr {
        println!("{:?}", i);
    }
}
