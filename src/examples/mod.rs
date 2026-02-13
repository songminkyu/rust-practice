pub mod hellow;
pub mod tokio_demo;
pub mod enum_match;
pub mod syntax;

#[allow(dead_code)]
pub async fn run_all() {
    println!("\n=== Running All Examples ===\n");
    
    // Syntax examples
    println!("--- 1. Syntax Basics ---");
    syntax::variables::example();
    syntax::control_flow::example();
    syntax::ownership::example();
    syntax::structs::example();
    syntax::collections::example();
    syntax::error_handling::example();

    // Enum match
    println!("\n--- 2. Enum Match ---");
    let cmd = enum_match::Command::Download {
        url: "http://example.com".to_string(),
        output: "file.zip".to_string(),
        verbose: true,
    };
    enum_match::execute(cmd);

    // Tokio demos
    println!("\n--- 3. Tokio Demos ---");
    tokio_demo::run_example().await;
    tokio_demo::run_when_all_example().await;
    tokio_demo::run_join_all_example().await;
}
