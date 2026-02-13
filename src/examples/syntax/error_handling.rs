#![allow(dead_code)]
use std::fs::File;
use std::io::ErrorKind;
use std::io::{self, Read};

// 1. Result Enum
fn read_username_from_file() -> Result<String, io::Error> {
    // ? operator propagates error
    let mut s = String::new();
    // Assuming hello.txt exists for this example, or handled gracefully
    File::open("hello.txt")?.read_to_string(&mut s)?;
    Ok(s)
}

// 2. Custom Error Type (Simple)
#[derive(Debug)]
struct CustomError {
    details: String,
}

fn divide(x: f64, y: f64) -> Result<f64, CustomError> {
    if y == 0.0 {
        Err(CustomError {
            details: String::from("Cannot divide by zero"),
        })
    } else {
        Ok(x / y)
    }
}

pub fn example() {
    println!("  [Error Handling]");

    // 1. Result Handling with match
    let f = File::open("hello.txt");

    let _f = match f {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(fc) => fc,
                Err(e) => panic!("Problem creating the file: {:?}", e),
            },
            other_error => {
                panic!("Problem opening the file: {:?}", other_error)
            }
        },
    };

    // 2. Unwrapping (Panic on error)
    // let f = File::open("hello.txt").unwrap();
    // let f = File::open("hello.txt").expect("Failed to open hello.txt");

    // 3. Propagating Errors
    match read_username_from_file() {
        Ok(s) => println!("    Read from hello.txt (length: {})", s.len()),
        Err(e) => println!("    Error reading file: {:?}", e),
    }

    // 4. Custom Error
    match divide(10.0, 0.0) {
        Ok(val) => println!("    Division result: {}", val),
        Err(e) => println!("    Division failed: {:?}", e),
    }

    // Clean up
    let _ = std::fs::remove_file("hello.txt");
}
