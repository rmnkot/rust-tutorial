use std::fmt::{Debug, Display};

use traits::{traits::Summary, tweet::Tweet};

pub fn notify(item: &impl Summary) {
    println!("Breaking news, {}", item.summarize());
}

pub fn notify1<T: Summary>(item: &T) {
    println!("Breaking news, {}", item.summarize());
}

pub fn nn(item1: &impl Summary, item2: &impl Summary) {}
pub fn nn1<T: Summary>(item1: &T, item2: &T) {}

//Specifying Multiple Trait Bounds
pub fn n(item: &(impl Summary + Display)) {}
pub fn n1<T: Summary + Display>(item: &T) {}

// Trait Bounds with where Clauses
// instead
pub fn some_fn<T: Display + Clone, U: Clone + Debug>(t: &T, u: &U) -> i32 {
    5
}
// can use
pub fn some_fn1<T, U>(t: &T, u: &U) -> i32
where
    T: Display + Clone,
    U: Clone + Debug,
{
    4
}

// Returning Types that Implement Traits
pub fn return_summarizable() -> impl Summary {
    Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        retweet: false,
    }
}
