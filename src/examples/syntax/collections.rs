#![allow(dead_code, unused_variables)]
use std::collections::HashMap;

pub fn example() {
    println!("  [Collections]");

    // 1. Vector (Growable array)
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);

    // Initializing with macro
    let v2 = vec![1, 2, 3];

    // Accessing elements
    let third: &i32 = &v[2];
    println!("    The third element is {}", third);

    // Iterating
    print!("    Vector iteration: ");
    for i in &v {
        print!("{} ", i);
    }
    println!();

    // 2. String (Growable utf-8 encoded text)
    let mut s = String::from("foo");
    s.push_str("bar");
    s.push('!');
    println!("    String: {}", s);

    // Concatenation
    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    let s3 = s1 + &s2; // s1 has been moved here and can no longer be used
    println!("    Concatenation: {}", s3);

    // 3. HashMap
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    let team_name = String::from("Blue");
    let score = scores.get(&team_name); // Returns Option<&i32>

    match score {
        Some(s) => println!("    HashMap: {} team score is {}", team_name, s),
        None => println!("    HashMap: Team not found"),
    }

    // Iterating HashMap
    print!("    HashMap iteration: ");
    for (key, value) in &scores {
        print!("{}: {} ", key, value);
    }
    println!();
}
