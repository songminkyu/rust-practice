mod examples;

#[tokio::main]
async fn main() {
    println!("=== Rust Test Project ===");
    
    // You can run all examples at once:
    examples::run_all().await;
    
    // Or run specific ones:
    let message = examples::hellow::hello_rust::greet("Rust Learner");
    println!("{}", message);

    println!("\nTip: Use 'cargo test' to run Tokio async examples individually.");
}