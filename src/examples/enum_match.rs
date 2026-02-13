#![allow(dead_code)]
// Enum with struct-like variants
pub enum Command {
    // Variant with named fields
    Download {
        url: String,
        output: String,
        verbose: bool,
    },
    // Variant with named fields
    List {
        directory: String,
        all: bool,
    },
    // Simple variant
    Quit,
}

pub fn execute(cmd: Command) {
    match cmd {
        // Destructuring the fields inside the match arm
        Command::Download {
            url,
            output,
            verbose } => {
            println!("Executing Download:");
            println!("  URL: {}", url);
            println!("  Output: {}", output);
            if verbose {
                println!("  (Verbose mode enabled)");
            }
        }
        // You can also ignore some fields with ..
        Command::List {
            directory,
            ..
        } => {
            println!("Executing List for directory: {}", directory);
            // 'all' field is ignored here
        }
        Command::Quit => {
            println!("Executing Quit");
        }
    }
}
