use crate::traits::{DefaultSummary, Summary};

pub struct Article {
    pub heading: String,
    pub author: String,
}

impl DefaultSummary for Article {}

pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl NewsArticle {
    pub fn some_fn(&self) -> String {
        String::from("test_string")
    }
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
    fn summarize_author(&self) -> String {
        format!("Author: {}, text: {}", self.author, self.summarize())
    }
}

impl DefaultSummary for NewsArticle {}
