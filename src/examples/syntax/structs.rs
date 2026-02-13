#![allow(dead_code)]
// 1. Struct Definition
struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}

// 2. Tuple Structs
struct Color(i32, i32, i32);

// 3. Methods
impl User {
    fn new(username: String, email: String) -> User {
        User {
            username,
            email,
            sign_in_count: 1,
            active: true,
        }
    }

    fn print_info(&self) {
        println!("    Use: {} ({}) - Active: {}", self.username, self.email, self.active);
    }
}

// 4. Traits (Abstract behavior)
pub trait Summary {
    fn summarize(&self) -> String;
}

struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

struct Tweet {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub retweet: bool,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

pub fn example() {
    println!("  [Structs & Traits]");

    // Struct Instantiation
    let user1 = User::new(String::from("user1"), String::from("user1@example.com"));
    user1.print_info();
    
    // Tuple Struct
    let black = Color(0, 0, 0);
    println!("    Tuple Struct: ({}, {}, {})", black.0, black.1, black.2);

    // Traits Usage
    let tweet = Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        retweet: false,
    };

    println!("    Trait implementation: 1 new tweet: {}", tweet.summarize());
}
