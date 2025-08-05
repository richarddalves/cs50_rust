//! Simple input functions for Rust, inspired by CS50's C library.
//!
//! This library provides straightforward functions for getting user input,
//! similar to those used in Harvard's CS50 course. Each function will
//! continue prompting until it receives valid input.
//!
//! Note: This is an unofficial project and is not affiliated with Harvard
//! University or the CS50 course.

use std::fmt::Display;
use std::io::{self, Write};
use std::str::FromStr;

/// Generic helper that implements the retry loop for numeric types
fn get_input_internal<T>(prompt: &str) -> T
where
    T: FromStr,
    T::Err: Display,
{
    loop {
        print!("{}", prompt);
        io::stdout().flush().expect("Failed to flush stdout");

        let mut buffer = String::new();
        io::stdin()
            .read_line(&mut buffer)
            .expect("Failed to read from stdin");

        let trimmed = buffer.trim();

        match trimmed.parse::<T>() {
            Ok(value) => return value,
            Err(_) => continue,
        }
    }
}

/// Gets a single character from the user.
///
/// The input must be exactly one character (after trimming whitespace).
/// If the user enters more or less than one character, they will be
/// prompted again.
pub fn get_char(prompt: &str) -> char {
    loop {
        print!("{}", prompt);
        io::stdout().flush().expect("Failed to flush stdout");

        let mut buffer = String::new();
        io::stdin()
            .read_line(&mut buffer)
            .expect("Failed to read from stdin");

        let trimmed = buffer.trim();

        if trimmed.len() == 1 {
            return trimmed.chars().next().unwrap();
        }
    }
}

/// Gets a boolean value from the user.
///
/// Accepts: true, false, 1, 0, yes, no, y, n (case insensitive)
pub fn get_bool(prompt: &str) -> bool {
    loop {
        print!("{}", prompt);
        io::stdout().flush().expect("Failed to flush stdout");

        let mut buffer = String::new();
        io::stdin()
            .read_line(&mut buffer)
            .expect("Failed to read from stdin");

        let trimmed = buffer.trim().to_lowercase();

        match trimmed.as_str() {
            "true" | "1" | "yes" | "y" => return true,
            "false" | "0" | "no" | "n" => return false,
            _ => continue,
        }
    }
}

/// Gets a signed 8-bit integer (-128 to 127)
pub fn get_i8(prompt: &str) -> i8 {
    get_input_internal(prompt)
}

/// Gets a signed 16-bit integer (-32,768 to 32,767)
pub fn get_i16(prompt: &str) -> i16 {
    get_input_internal(prompt)
}

/// Gets a signed 32-bit integer (-2,147,483,648 to 2,147,483,647)
pub fn get_i32(prompt: &str) -> i32 {
    get_input_internal(prompt)
}

/// Gets a signed 32-bit integer. Alias for CS50 compatibility.
pub fn get_int(prompt: &str) -> i32 {
    get_i32(prompt)
}

/// Gets a signed 64-bit integer
pub fn get_i64(prompt: &str) -> i64 {
    get_input_internal(prompt)
}

/// Gets a signed 64-bit integer. Alias for CS50 compatibility.
pub fn get_long(prompt: &str) -> i64 {
    get_i64(prompt)
}

/// Gets a signed 128-bit integer
pub fn get_i128(prompt: &str) -> i128 {
    get_input_internal(prompt)
}

/// Gets an unsigned 8-bit integer (0 to 255)
pub fn get_u8(prompt: &str) -> u8 {
    get_input_internal(prompt)
}

/// Gets an unsigned 16-bit integer (0 to 65,535)
pub fn get_u16(prompt: &str) -> u16 {
    get_input_internal(prompt)
}

/// Gets an unsigned 32-bit integer (0 to 4,294,967,295)
pub fn get_u32(prompt: &str) -> u32 {
    get_input_internal(prompt)
}

/// Gets an unsigned 64-bit integer
pub fn get_u64(prompt: &str) -> u64 {
    get_input_internal(prompt)
}

/// Gets an unsigned 128-bit integer
pub fn get_u128(prompt: &str) -> u128 {
    get_input_internal(prompt)
}

/// Gets a 32-bit floating point number.
///
/// Note: In Rust, f64 is generally preferred over f32 for most use cases.
/// This function returns f32 to maintain compatibility with CS50's get_float().
pub fn get_f32(prompt: &str) -> f32 {
    get_input_internal(prompt)
}

/// Gets a 32-bit float. Alias for CS50 compatibility.
///
/// Returns f32 to match the behavior of CS50's get_float().
/// Consider using get_double() or get_f64() for better precision.
pub fn get_float(prompt: &str) -> f32 {
    get_f32(prompt)
}

/// Gets a 64-bit floating point number
pub fn get_f64(prompt: &str) -> f64 {
    get_input_internal(prompt)
}

/// Gets a 64-bit float. Alias for CS50 compatibility.
pub fn get_double(prompt: &str) -> f64 {
    get_f64(prompt)
}

/// Gets a pointer-sized signed integer
pub fn get_isize(prompt: &str) -> isize {
    get_input_internal(prompt)
}

/// Gets a pointer-sized unsigned integer
pub fn get_usize(prompt: &str) -> usize {
    get_input_internal(prompt)
}

/// Gets a string from the user.
///
/// The string is trimmed of leading and trailing whitespace.
/// Unlike numeric input functions, this accepts any input and
/// never retries.
pub fn get_string(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().expect("Failed to flush stdout");

    let mut buffer = String::new();
    io::stdin()
        .read_line(&mut buffer)
        .expect("Failed to read from stdin");

    buffer.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_type_parsing() {
        // Verify that the parse trait works as expected for our types
        assert_eq!("42".parse::<i32>().unwrap(), 42);
        assert_eq!("3.14".parse::<f64>().unwrap(), 3.14);
        assert_eq!("255".parse::<u8>().unwrap(), 255);

        // Verify that invalid inputs fail appropriately
        assert!("abc".parse::<i32>().is_err());
        assert!("256".parse::<u8>().is_err());
        assert!("-1".parse::<u32>().is_err());
    }
}
