pub trait Summary {
    fn summarize(&self) -> String;
    fn summarize_author(&self) -> String;
}

pub trait DefaultSummary {
    fn default_summarize(&self) -> String {
        String::from("(Read more...)")
    }
}
