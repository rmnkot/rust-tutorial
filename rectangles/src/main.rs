#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn calculate_area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other_rect: &Rectangle) -> bool {
        self.width > other_rect.width && self.height > other_rect.height
    }

    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}

fn main() {
    // Simple
    // let width1 = 30;
    // let height1 = 50;
    // println!(
    //     "The calculate_area of the rectangle is {} square pixels.",
    //     calculate_area(width1, height1)
    // );

    // Tuple
    // let rect_dimensions = (30, 50);
    // println!(
    //     "The calculate_area of the rectangle is {} square pixels.",
    //     calculate_area(rect_dimensions)
    // );

    // Struct
    // let scale = 2;
    // let rectangle = Rectangle {
    //     width: dbg!(30 * scale),
    //     height: 50,
    // };
    // println!(
    //     "The calculate_area of the rectangle is {} square pixels.",
    //     rectangle.calculate_area()
    // );
    // println!(
    //     "The calculate_area of the rectangle is {} square pixels.",
    //     calculate_area(&rectangle)
    // );
    // println!("{:#?}", rectangle);
    // dbg!(&rectangle);

    let rect1 = Rectangle {
        width: 50,
        height: 60,
    };
    let rect2 = Rectangle {
        width: 40,
        height: 50,
    };
    let rect3 = Rectangle {
        width: 60,
        height: 50,
    };

    let square = Rectangle::square(40);

    dbg!(square);

    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3));
}

// fn calculate_area(width: u32, height: u32) -> u32 {
//     width * height
// }

// fn calculate_area(dimensions: (u32, u32)) -> u32 {
//     dimensions.0 * dimensions.1
// }

// fn calculate_area(rectangle: &Rectangle) -> u32 {
//     rectangle.width * rectangle.height
// }
