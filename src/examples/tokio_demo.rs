use tokio::time::{sleep, Duration};

pub async fn run_example() {
    println!("Tokio example starting...");

    let task1 = tokio::spawn(async {
        sleep(Duration::from_secs(1)).await;
        println!("Task 1 completed after 1 second");
    });

    let task2 = tokio::spawn(async {
        sleep(Duration::from_secs(2)).await;
        println!("Task 2 completed after 2 seconds");
    });

    let _ = tokio::join!(task1, task2);

    println!("Tokio example finished!");
}

// C# Task.WhenAll (Batch processing)
pub async fn run_when_all_example() {
    println!("\n[Tokio WhenAll Example]");
    
    // 1. Create a vector to hold the JoinHandles
    let mut handles = vec![];

    for i in 1..=5 {
        // spawn tasks
        let handle = tokio::spawn(async move {
            let delay_ms = i * 200;
            sleep(Duration::from_millis(delay_ms)).await;
            println!("    Task {} finished ({}ms)", i, delay_ms);
            // Return a value
            i * 10 
        });
        handles.push(handle);
    }

    println!("    Waiting for 5 tasks...");

    // 2. Await all handles
    // Since tasks are already running in background, iterating and awaiting 
    // ensures we wait for all to complete.
    let mut results = Vec::new();
    for handle in handles {
        // The await here waits for the task to finish if it hasn't already.
        // It returns Result<T, JoinError>
        match handle.await {
            Ok(value) => results.push(value),
            Err(e) => println!("    Task failed: {:?}", e),
        }
    }
    
    println!("    All done! Results: {:?}", results);
}

// futures::future::join_all Example (Simpler syntax)
pub async fn run_join_all_example() {
    println!("\n[Futures JoinAll Example]");
    use futures::future::join_all;

    let mut futures = vec![];

    for i in 1..=5 {
        // We push the async block directly (or a JoinHandle)
        // If we push JoinHandles, join_all waits for them.
        futures.push(tokio::spawn(async move {
            let delay_ms = i * 150;
            sleep(Duration::from_millis(delay_ms)).await;
            println!("    (JoinAll) Task {} finished", i);
            i * 20
        }));
    }

    println!("    Waiting for tasks using join_all...");
    
    // join_all takes a collection of futures and returns a single future 
    // that resolves to a Vec<Result<T, JoinError>> (if using spawn)
    let results = join_all(futures).await;

    // Unwrapping results from JoinHandle
    let processed_results: Vec<u64> = results.into_iter().map(|res| res.unwrap()).collect();

    println!("    All done! Results: {:?}", processed_results);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_basic_example() {
        println!("\n[Running Test: test_basic_example]");
        run_example().await;
    }

    #[tokio::test]
    async fn test_when_all_example() {
        println!("\n[Running Test: test_when_all_example]");
        run_when_all_example().await;
    }

    #[tokio::test]
    async fn test_join_all_example() {
        println!("\n[Running Test: test_join_all_example]");
        run_join_all_example().await;
    }
}
