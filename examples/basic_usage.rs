//! Basic usage example for cs50_rust library
//!
//! Run with: cargo run --example basic_usage

use cs50_rust::{get_bool, get_char, get_float, get_int, get_string};

fn main() {
    println!("CS50 Rust Library - Example Program");
    println!("====================================\n");

    // Get basic information
    let name = get_string("What's your name? ");
    println!("Hello, {}!\n", name);

    let age = get_int("How old are you? ");
    let birth_year = 2025 - age;
    println!("You were probably born in {}.\n", birth_year);

    // Demonstrate float input
    let height = get_float("What's your height in meters? ");
    let height_cm = (height * 100.0) as i32;
    println!("That's {} centimeters.\n", height_cm);

    // Demonstrate boolean input
    let likes_programming = get_bool("Do you like programming? (yes/no) ");
    if likes_programming {
        println!("Great! Keep learning!\n");
    } else {
        println!("Give it time, it grows on you.\n");
    }

    // Demonstrate character input
    let grade = get_char("What grade would you give this library? (A/B/C/D/F) ");
    match grade.to_ascii_uppercase() {
        'A' | 'B' => println!("Thank you!"),
        'C' => println!("We'll try to improve."),
        'D' | 'F' => println!("Sorry to hear that. Please open an issue on GitHub!"),
        _ => println!("That's not a valid grade, but okay."),
    }

    println!("\n====================================");
    println!("Thanks for trying the cs50_rust library!");
}
