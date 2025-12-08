// This chapter is dedicated to the iterators and closures.

use std::collections::HashMap;

// ITERATORS
// ================================================================================================

// ----- 1 --------------------------------------
// Write a function `word_frequencies(text: &str) -> Vec<(String, usize)>` that:
// - Splits the input text into words.
// - Normalizes them to lowercase.
// - Counts how many times each word appears.
// - Returns the result as a vector of `(word, count)` tuples, sorted by descending frequency.
// If some words have the same frequency, return them in alphabetical order.

pub fn word_frequencies(text: &str) -> Vec<(String, usize)> {
    let mut word_frequencies: Vec<(String, usize)> = Vec::new();
    let mut counter_frequencies = HashMap::new();
    text.split_whitespace().for_each(|word| {
        let freq = counter_frequencies.entry(word.to_lowercase()).or_insert(0);
        *freq += 1;
    });
    for (word, freq) in counter_frequencies {
        word_frequencies.push((word, freq));
    }
    word_frequencies
        .sort_by(|(word1, freq1), (word2, freq2)| freq2.cmp(freq1).then(word1.cmp(word2)));
    word_frequencies
}

// ----- 2 --------------------------------------
// Write a function `top_k_most_common_letters(text: &str, k: usize) -> Vec<(char, usize)>` that:
// - Counts the frequency of letters only (ignore spaces/punctuation).
// - Case-insensitive.
// - Sorts by descending frequency.
// - Returns the vector with top `k` letters.
// If some letters have the same frequency, return them in alphabetical order.

pub fn top_k_most_common_letters(text: &str, k: usize) -> Vec<(char, usize)> {
    let mut char_frequencies: Vec<(char, usize)> = Vec::new();
    let mut counter_frequencies = HashMap::new();
    text.chars().for_each(|char| {
        if char.is_alphabetic() {
            let freq = counter_frequencies.entry(char.to_ascii_lowercase()).or_insert(0);
            *freq += 1;
        }
    });
    for (char, freq) in counter_frequencies {
        char_frequencies.push((char, freq));
    }
    char_frequencies
        .sort_by(|(char1, freq1), (char2, freq2)| freq2.cmp(freq1).then(char1.cmp(char2)));
    char_frequencies[..k].to_vec()
}

// CLOSURES
// ================================================================================================

// ----- 3 --------------------------------------
// Write a function
// `filter_and_sort_names(names: Vec<String>, minimum_length: usize) -> Vec<String>` that:
// - Filters out names shorter than minimum_length.
// - Sorts the remaining names alphabetically (case-insensitive).
// - Returns the result.
// You must use closures in filtering and sorting.

pub fn filter_and_sort_names(names: Vec<String>, minimum_length: usize) -> Vec<String> {
    let mut filtered_name: Vec<String> =
        names.iter().filter(|name| name.len() >= minimum_length).cloned().collect();
    filtered_name.sort_by_key(|name1| name1.to_ascii_lowercase());
    filtered_name
}

// ----- 4 --------------------------------------
// Create a function `group_students_by_grade` that:
// - Accepts a `Vec<(String, u32)>` where each tuple is `(student_name, grade)`.
// - Groups students into some map where the key is the grade and the value is a vector of names.
// - Uses closures for grouping logic.
// - Returns the grouped map, sorted internally by student names.

pub fn group_students_by_grade(students: Vec<(String, u32)>) -> HashMap<u32, Vec<String>> {
    let mut grouped_map: HashMap<u32, Vec<String>> = HashMap::new();
    students.iter().for_each(|(student_name, grade)| {
        let vec_names = grouped_map.entry(*grade).or_default();
        vec_names.push(student_name.clone());
    });
    grouped_map
        .iter_mut()
        .for_each(|(_, vec_names)| vec_names.sort_by_key(|name1| name1.to_ascii_lowercase()));
    grouped_map
}
