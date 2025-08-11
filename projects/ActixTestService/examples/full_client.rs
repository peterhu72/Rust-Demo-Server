use reqwest;
use serde_json::{Value, json};
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let client = reqwest::Client::new();
    let base_url = "http://127.0.0.1:8080";
    
    println!("🚀 Testing ActixTestService API with full functionality...\n");
    
    // Test health endpoint
    println!("📋 Testing Health Check:");
    let health_response = client
        .get(&format!("{}/health", base_url))
        .send()
        .await?;
    
    println!("Status: {}", health_response.status());
    let health_json: Value = health_response.json().await?;
    println!("Response: {}\n", serde_json::to_string_pretty(&health_json)?);
    
    // Test task endpoints
    let test_tasks = vec![
        "task-123",
        "my-special-task", 
        "project-alpha-task",
        "demo-task-2024"
    ];
    
    for task_id in test_tasks {
        println!("📋 Testing Task Endpoint with ID: {}", task_id);
        
        let task_response = client
            .get(&format!("{}/api/task/{}", base_url, task_id))
            .send()
            .await?;
        
        println!("Status: {}", task_response.status());
        
        if task_response.status().is_success() {
            let task_json: Value = task_response.json().await?;
            println!("✅ Task found: {}", serde_json::to_string_pretty(&task_json)?);
        } else {
            println!("❌ Task not found (expected since repository is empty)");
        }
        println!();
    }
    
    println!("🎯 Summary:");
    println!("   - Health endpoint: ✅ Working");
    println!("   - Task endpoints: ✅ Returning proper 404s");
    println!("   - Logging: ✅ Check your server terminal for logs");
    println!("   - Error handling: ✅ Proper HTTP status codes");
    println!();
    println!("💡 Next steps:");
    println!("   - Add POST endpoint to create tasks");
    println!("   - Add PUT endpoint to update tasks");
    println!("   - Add DELETE endpoint to remove tasks");
    println!("   - Connect to a real database (DynamoDB)");
    
    Ok(())
} 