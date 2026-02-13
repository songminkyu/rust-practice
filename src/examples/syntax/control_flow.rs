#![allow(dead_code)]
pub fn example() {
    println!("  [Control Flow]");

    // 1. if expressions
    let number = 6;
    if number % 4 == 0 {
        println!("    number is divisible by 4");
    } else if number % 3 == 0 {
        println!("    number is divisible by 3");
    } else {
        println!("    number is not divisible by 4, 3, or 2");
    }

    // if is an expression
    let condition = true;
    let number = if condition { 5 } else { 6 };
    println!("    Result of if expression: {}", number);

    // 2. loop (infinite loop)
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 10 {
            break count * 2; // Returning value from loop
        }
    };
    println!("    Result from loop: {}", result);

    // 3. while
    let mut number = 3;
    while number != 0 {
        println!("    {}!", number);
        number -= 1;
    }
    println!("    LIFTOFF!!!");

    // 4. for loop (iterating over collection)
    let a = [10, 20, 30, 40, 50];
    print!("    Iterating array: ");
    for element in a.iter() {
        print!("{} ", element);
    }
    println!();

    // 5. for loop (range)
    print!("    Range (1..4): ");
    for number in 1..4 {
        print!("{} ", number);
    }
    println!();
}
