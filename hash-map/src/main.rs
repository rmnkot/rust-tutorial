use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert("Yellow".to_string(), 50);

    // let current_team = String::from("Blue");
    // let team_score = scores.get(&current_team).copied().unwrap_or(0);

    // println!("{team_score}");

    for (key, value) in &scores {
        println!("{key}: {value}");
    }

    let field_name = String::from("Favorite color");
    let field_value = String::from("Blue");

    let mut map: HashMap<String, String> = HashMap::new();
    map.insert(field_name, field_value);

    // Override
    scores.insert(String::from("Blue"), 33);

    // Add in case absent
    scores.entry(String::from("Green")).or_insert(4);
    scores.entry(String::from("Blue")).or_insert(70);
    // println!("{:?}", scores);

    let text = "hello world wonderful world";
    let mut text_map = HashMap::new();

    for word in text.split_whitespace() {
        let count = text_map.entry(word).or_insert(0);
        *count += 1;
    }
    println!("{:?}", text_map);
}
