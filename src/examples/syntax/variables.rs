#![allow(dead_code)]
pub fn example() {
    println!("  [Variables & Types]");

    // 1. Immutability by default
    let x = 5;
    println!("    Immutable x: {}", x);
    // x = 6; // Error: cannot assign twice to immutable variable

    // 2. Mutability
    let mut y = 5;
    println!("    Mutable y (before): {}", y);
    y = 6;
    println!("    Mutable y (after): {}", y);

    // 3. Constants (Start with caps, must have type annotation)
    const MAX_POINTS: u32 = 100_000;
    println!("    Constant: {}", MAX_POINTS);

    // 4. Shadowing
    let spaces = "   ";
    let spaces = spaces.len(); // Shadowing with different type
    println!("    Shadowed spaces (len): {}", spaces);

    // 5. Scalar Types
    let int_val: i32 = -10;
    let float_val: f64 = 2.5;
    let bool_val: bool = true;
    let char_val: char = '😻';

    println!("    Scalar Types: {}, {}, {}, {}", int_val, float_val, bool_val, char_val);

    // 6. Compound Types: Tuple
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (a, b, _) = tup; // Destructuring
    println!("    Tuple: ({}, {}, {})", tup.0, tup.1, tup.2);
    println!("    Destructuring: a={}, b={}", a, b);

    // 7. Compound Types: Array (Fixed size, stack allocated)
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    println!("    Array first element: {}", months[0]);
}
