pub mod test_fns;

use test_fns::notify;
use traits::news_article::NewsArticle;
use traits::pair::Pair;
use traits::traits::{DefaultSummary, Summary};
use traits::tweet::Tweet;

fn main() {
    let news_article = NewsArticle {
        author: String::from("John"),
        headline: String::from("Big header"),
        location: String::from("Kyiv"),
        content: String::from("lorem ipsum"),
    };

    news_article.some_fn();

    println!("{}", news_article.summarize());

    let tweet = Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        retweet: false,
    };

    println!("tweet = {}", tweet.summarize());
    println!("default - {}", news_article.default_summarize());

    notify(&tweet);

    let pair = Pair { x: 5, y: 4 };
    let pair1 = Pair::new(2, 3);
    pair.cmp_display();
}
