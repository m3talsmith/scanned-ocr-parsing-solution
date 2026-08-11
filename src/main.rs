use std::fs;
use serde::{Serialize, Deserialize};
use regex::Regex;

#[derive(Debug, Serialize, Deserialize)]
struct Example {
    #[serde(rename = "A")]
    a: String,
    #[serde(rename = "B")]
    b: String,
    #[serde(rename = "E")]
    e: bool,
}

fn load_examples(filename: &str) -> Vec<Example> {
    let file = fs::read_to_string(filename).unwrap();
    let examples: Vec<Example> = serde_json::from_str(&file).expect("Failed to parse examples");
    examples
}

fn valid_word(word: &str) -> bool {
    if let Ok(re) = Regex::new(r"^[a-zA-Z]+[0-9]*[a-zA-Z]*$") {
        return re.is_match(word);
    }
    false
}

fn normalize_word(word: &str) -> String {
    let mut new_word = String::new();
    for char in word.chars() {
        let c = char.to_string();
        if let Ok(number) = c.parse::<i32>() {
            for _ in 0..number {
                new_word.push('?');
            }
            continue;
        }
        new_word.push(char);
    }
    new_word
}

fn compare_words(word1: &str, word2: &str) -> bool {
    let left = normalize_word(word1);
    let right = normalize_word(word2);
    if left.len() != right.len() {
        return false;
    }
    for (i, char) in left.chars().enumerate() {
        if char == '?' {
            continue;
        }
        if right.chars().nth(i).unwrap() == '?' {
            continue;
        }
        if char != right.chars().nth(i).unwrap() {
            return false;
        }
    }
    true
}

fn main() {
    let examples = load_examples("examples.json");
    for (i, example) in examples.iter().enumerate() {
        let result = compare_words(&example.a, &example.b);
        if result != example.e {
            println!(" [FAILED] {}: {}, {}, expected: {}, got: {}", i, example.a, example.b, example.e, result);
        } else {
            println!(" [PASSED] {}: {}, {}, {}", i, example.a, example.b, result);
        }
    }
}
