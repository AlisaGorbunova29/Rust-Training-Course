// This chapter is dedicated to the generics, traits and lifetimes.

// GENERICS
// ================================================================================================

// ----- 1 --------------------------------------
// Implement a generic struct `Pair<T>` that holds two values of the same type.
// Add a method `max(&self) -> &T` that returns the larger value.

// IMPLEMENT HERE:
pub struct Pair<T: PartialOrd> {
    first: T,
    second: T,
}

impl<T: PartialOrd> Pair<T> {
    pub fn new(first: T, second: T) -> Pair<T> {
        Pair { first, second }
    }
    pub fn max(&self) -> &T {
        if self.first >= self.second {
            &self.first
        } else {
            &self.second
        }
    }
}

// TRAITS AND TRAIT BOUNDS
// ================================================================================================

// ----- 2 --------------------------------------
// Define a trait `Area` with a method `area(&self) -> f64` which calculates an area of the figure.
// Implement it for a `Rectangle` struct with fields `width` and `height`.

// IMPLEMENT HERE:

pub trait Area {
    fn area(&self) -> f64;
}

pub struct Rectangle {
    width: f32,
    height: f32,
}

impl Rectangle {
    pub fn new(width: f32, height: f32) -> Rectangle {
        Rectangle { width, height }
    }
}

impl Area for Rectangle {
    fn area(&self) -> f64 {
        self.width as f64 * self.height as f64
    }
}

// ----- 3 --------------------------------------
// Define a trait `Summarize` with method `summary(&self) -> String`.
// Implement it for two structs:
// - `Article { title, author, content }`
// - `Tweet { username, content }`
//
// Then, write a generic function `notify<T: Summarize>(item: &T) -> String` that returns a
// formatted notification string using a `summary` method.

// IMPLEMENT HERE:

pub trait Summarize {
    fn summary(&self) -> String;
}

pub struct Article {
    title: String,
    author: String,
    content: String,
}

impl Article {
    pub fn new(title: String, author: String, content: String) -> Article {
        Article { title, author, content }
    }
}

impl Summarize for Article {
    fn summary(&self) -> String {
        format!("{} by {}", self.title, self.author)
    }
}

pub struct Tweet {
    username: String,
    content: String,
}

impl Summarize for Tweet {
    fn summary(&self) -> String {
        format!("@{}: {}", self.username, self.content)
    }
}

impl Tweet {
    pub fn new(username: String, content: String) -> Tweet {
        Tweet { username, content }
    }
}

pub fn notify<T: Summarize>(item: &T) -> String {
    format!("Breaking news: {}", item.summary())
}

// LIFETIMES
// ================================================================================================

// ----- 4 --------------------------------------
// Write a function `longest_string(first: &str, second: &str) -> &str` that returns the longer of
// two string slices. Add the lifetimes where needed.

// IMPLEMENT HERE:
pub fn longest_string<'a>(first: &'a str, second: &'a str) -> &'a str {
    if first.len() >= second.len() { first } else { second }
}

// ----- 5 --------------------------------------
// Define a struct `Book` with fields:
// - title: &str
// - content: &str
//
// Implement a method `longest_word(&self) -> Option<&str>` that returns the longest word in the
// book’s content. Return `None` if the content is empty.
//
// Add the lifetimes where needed.

// IMPLEMENT HERE:

pub struct Book<'a> {
    title: &'a str,
    content: &'a str,
}

impl<'a> Book<'a> {
    pub fn new(title: &'a str, content: &'a str) -> Book<'a> {
        Book { title, content }
    }
    pub fn longest_word(&self) -> Option<&str> {
        if self.content.is_empty() {
            None
        } else {
            let words_in_content: Vec<&str> = self.content.split_whitespace().collect();
            let mut longest_word = "";
            let mut max_len = 0;
            for word in words_in_content {
                if word.len() > max_len {
                    max_len = word.len();
                    longest_word = word
                }
            }
            Some(longest_word)
        }
    }
}
