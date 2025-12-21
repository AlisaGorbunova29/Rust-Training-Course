// This chapter is dedicated to the error handling, tests and documentation.

// RESULT
// ================================================================================================

// ----- 1 --------------------------------------
// Write a function `first_char(text: &str) -> Result<char, String>` that returns the first
// character of a string or an error message "Empty string" if the string is empty.

pub fn first_char(text: &str) -> Result<char, String> {
    if text.is_empty() {
        Err("Empty string".to_string())
    } else {
        let mut chars_in_text = text.chars();
        Ok(chars_in_text.next().unwrap())
    }
}

// ----- 2 --------------------------------------
// Write a function `read_numbers_from_str(line: &str) -> Result<Vec<i32>, String>` that reads a
// line of integers separated by whitespace and parses each integer as i32. In case the value cannot
// be parsed (if it is not an integer) return the `Err("Invalid number")` result.

pub fn read_numbers_from_str(line: &str) -> Result<Vec<i32>, String> {
    let values: Vec<&str> = line.split_whitespace().collect();
    let mut res = Vec::new();
    let mut flag = false;
    for value in &values {
        match value.parse::<i32>() {
            Ok(num) => res.push(num),
            Err(_) => flag = true,
        }
    }
    if flag {
        Err("Invalid number".to_string())
    } else {
        Ok(res)
    }
}

// OPTION
// ================================================================================================

// ----- 3 --------------------------------------
// You have a struct `UserProfile` with fields `username: String` and `email: Option<String>`.
//
// Implement a method `get_email_domain(&self) -> Option<String>` that:
// - If the email exists, extracts the domain (the part after @).
// - If the email is missing, returns `None`.

// IMPLEMENT HERE:
pub struct UserProfile {
    #[allow(dead_code)]
    username: String,
    email: Option<String>,
}

impl UserProfile {
    pub fn new(username: String, email: Option<String>) -> Self {
        UserProfile { username, email }
    }

    pub fn get_email_domain(&self) -> Option<String> {
        match &self.email {
            Some(email) => email.find("@").map(|idx| email[idx + 1..].to_string()),
            None => None,
        }
    }
}

// WRITING TESTS
// ================================================================================================

// ----- 4 --------------------------------------
// Write unit tests for the `factorial(n: u32) -> u64` function.

fn factorial(n: u32) -> u64 {
    match n {
        0 | 1 => 1,
        _ => n as u64 * factorial(n - 1),
    }
}

#[cfg(test)]
mod factorial_tests {

    use crate::tasks::c6_error_handling_tests_docs::factorial;

    #[test]
    fn test_factorial_0() {
        assert_eq!(factorial(0), 1);
    }

    #[test]
    fn test_factorial_1() {
        assert_eq!(factorial(1), 1);
    }

    #[test]
    fn test_factorial_6() {
        assert_eq!(factorial(6), 720);
    }
}

// ----- 5 --------------------------------------
// Write unit tests for the `is_prime(n: u64) -> bool` function checking both prime and non-prime
// numbers.

fn is_prime(number: u64) -> bool {
    if number < 2 {
        return false;
    }
    for divisor in 2..=((number as f64).sqrt() as u64) {
        if number.is_multiple_of(divisor) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod prime_tests {
    use crate::tasks::c6_error_handling_tests_docs::is_prime;

    #[test]
    fn test_prime() {
        assert!(is_prime(2));
        assert!(is_prime(29));
        assert!(is_prime(397));
    }

    #[test]
    fn test_no_prime() {
        assert!(!is_prime(1));
        assert!(!is_prime(35));
        assert!(!is_prime(144));
    }
}

// WRITING DOCS
// ================================================================================================

// ----- 6 --------------------------------------
// You have an implemented `TemperatureLog` struct below, which stores a city name and a list of
// daily temperature readings. This struct have a constructor, an `add_reading` method which just
// ads a new value to the `readings` vector and an `average` method which returns an average value
// of the readings of there are some.
//
// Your task is to add doc comments:
// - High-level purpose of the struct.
// - Inline docs for each field and method.
//
// In case you want something more than хор(5):
// - Additionally white the usage example for the `TemperatureLog` in the high-level docs.
// - For the `average` method additionally write an example of its usage.

/// Stores information about daily temperatures for the city.
///
/// ### Example:
///
/// ```
/// use crate::tasks::c6_error_handling_tests_docs::TemperatureLog;
/// let mut saratov_weather = TemperatureLog::new("Saratov");
/// saratov_weather.add_reading(2.0);
/// saratov_weather.add_reading(1.0);
/// saratov_weather.add_reading(0.0);
/// saratov_weather.add_reading(-2.0);
/// assert_eq!(saratov_weather.average(), 0.25);
/// ```
#[allow(dead_code)]
pub struct TemperatureLog {
    pub city: String,
    pub readings: Vec<f64>,
}

#[allow(dead_code)]
impl TemperatureLog {
    /// Creates a new structure throughout the city.
    ///
    /// ### Example:
    ///
    /// ```
    /// use crate::tasks::c6_error_handling_tests_docs::TemperatureLog;
    /// let mut saratov_weather = TemperatureLog::new("Saratov");
    /// ```
    pub fn new(city: &str) -> Self {
        Self {
            city: city.to_string(),
            readings: Vec::new(),
        }
    }

    ///
    /// Adds a new weather value.
    ///
    /// ### Example:
    ///
    /// ```
    /// use crate::tasks::c6_error_handling_tests_docs::TemperatureLog;
    /// let mut saratov_weather = TemperatureLog::new("Saratov");
    /// saratov_weather.add_reading(2.0);
    /// ```
    pub fn add_reading(&mut self, value: f64) {
        self.readings.push(value);
    }

    /// Gives the average temperature for a specific city.
    ///
    /// ### Example:
    ///
    /// ```
    /// use crate::tasks::c6_error_handling_tests_docs::TemperatureLog;
    /// let mut moscow_weather = TemperatureLog::new("Moscow");
    /// assert_eq!(moscow_weather.average(), None)
    ///
    /// let mut saratov_weather = TemperatureLog::new("Saratov");
    /// saratov_weather.add_reading(2.0);
    /// saratov_weather.add_reading(1.0);
    /// saratov_weather.add_reading(0.0);
    /// saratov_weather.add_reading(-2.0);
    /// assert_eq!(saratov_weather.average(), 0.25);
    /// ```
    pub fn average(&self) -> Option<f64> {
        if self.readings.is_empty() {
            return None;
        }
        let sum_of_readings: f64 = self.readings.iter().sum();
        Some(sum_of_readings / self.readings.len() as f64)
    }
}
