#![allow(dead_code)]
pub fn example() {
    println!("  [Ownership & Borrowing]");

    // 1. Move Semantics
    let s1 = String::from("hello");
    let s2 = s1; // s1 is moved to s2
    // println!("{}, world!", s1); // Error: value borrowed here after move
    println!("    Move: s1 was moved to s2. s2 = {}", s2);

    // 2. Clone (Deep copy)
    let s3 = s2.clone();
    println!("    Clone: s2 = {}, s3 = {}", s2, s3); // Both valid

    // 3. Copy Trait (Stack-only data: integers, floats, bool, char, tuples with Copy types)
    let x = 5;
    let y = x;
    println!("    Copy: x = {}, y = {}", x, y); // x is valid because i32 implements Copy

    // 4. References and Borrowing
    let s4 = String::from("hello");
    let len = calculate_length(&s4); // pass reference (borrow)
    println!("    Borrow: The length of '{}' is {}.", s4, len);

    // 5. Mutable References
    let mut s5 = String::from("hello");
    change(&mut s5); // pass mutable reference
    println!("    Mutable Borrow: Changed to '{}'", s5);

    // 6. Slice (Reference to a contiguous sequence)
    let s = String::from("hello world");
    let hello = &s[0..5];
    let world = &s[6..11];
    println!("    Slices: '{}', '{}'", hello, world);
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}
