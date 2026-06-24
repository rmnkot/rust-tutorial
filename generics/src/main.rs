// struct Point<T> {
//     x: T,
//     y: T,
// }

// struct Point<T, U> {
//     x: T,
//     y: U,
// }

// impl<T, U> Point<T, U> {
//     fn x(&self) -> &T {
//         &self.x
//     }
//     fn y(&self) -> &U {
//         &self.y
//     }
// }

// impl Point<f32, f32> {
//     fn distance_from_origin(&self) -> f32 {
//         (self.x.powi(2) + self.y.powi(2)).sqrt()
//     }
// }

#[derive(Debug)]
struct Point<X1, Y1> {
    x: X1,
    y: Y1,
}

impl<X1, Y1> Point<X1, Y1> {
    fn mixup<X2, Y2>(self, other_point: &Point<X2, Y2>) -> Point<X1, &Y2> {
        Point {
            x: self.x,
            y: &other_point.y,
        }
    }
}

fn main() {
    // let number_list = vec![34, 50, 25, 100, 65];

    // let result = get_largest(&number_list);
    // println!("The largest number is {}", result);

    // let char_list = ['y', 'm', 'a', 'q', 'w'];
    // println!("text {:?}", char_list);

    // let result = get_largest(&char_list);
    // println!("The largest char is {}", result);

    // let int_point = Point { x: 1, y: 2 };
    // let float_point = Point { x: 0.1, y: 1.0 };
    // let int_float_point = Point { x: 0.1, y: 2 };
    // // ! int_point.distance_from_origin(); Error
    // float_point.distance_from_origin();

    // println!(
    //     "x point is {}, y point is {}",
    //     int_float_point.x(),
    //     int_float_point.y()
    // );

    let p1 = Point { x: 5, y: 10.4 };
    let p2 = Point { x: "Hello", y: 'c' };

    let p3 = p1.mixup(&p2);

    // println!("p1 {:?}", p1);
    println!("{:?}", p2);
    println!("p3.x = {}, p3.y = {}", p3.x, p3.y);
}

// pub fn get_largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
// let mut largest = &list[0];

//     for item in list {
//         if item > largest {
//             largest = item;
//         }
//     }
//     largest
// }
