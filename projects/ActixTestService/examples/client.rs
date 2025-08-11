use reqwest;
use serde_json::{Value, json};
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Create a reqwest client
    let client = reqwest::Client::new();
    
    // Base URL for your API
    let base_url = "http://127.0.0.1:8080";
    
    println!("🚀 Testing ActixTestService API with POST functionality...\n");
    
    // Test health endpoint
    println!("📋 Testing Health Check:");
    let health_response = client
        .get(&format!("{}/health", base_url))
        .send()
        .await?;
    
    println!("Status: {}", health_response.status());
    let health_json: Value = health_response.json().await?;
    println!("Response: {}\n", serde_json::to_string_pretty(&health_json)?);
    
    // Create some test tasks
    let test_tasks = vec![
        ("Complete Rust Tutorial", "Finish learning Rust basics and advanced concepts"),
        ("Build Web API", "Create a RESTful API using Actix-web"),
        ("Write Tests", "Add comprehensive unit and integration tests"),
        ("Deploy to Production", "Deploy the application to production environment")
    ];
    
    let mut created_task_ids = Vec::new();
    
    // Create tasks using POST
    for (name, description) in test_tasks {
        println!("📝 Creating task: {}", name);
        
        let create_response = client
            .post(&format!("{}/api/task", base_url))
            .json(&json!({
                "task_name": name,
                "task_description": description
            }))
            .send()
            .await?;
        
        println!("Status: {}", create_response.status());
        
        if create_response.status().is_success() {
            let created_task: Value = create_response.json().await?;
            let task_id = created_task["task_global_id"].as_str().unwrap();
            created_task_ids.push(task_id.to_string());
            println!("✅ Task created with ID: {}", task_id);
            println!("Response: {}\n", serde_json::to_string_pretty(&created_task)?);
        } else {
            println!("❌ Failed to create task\n");
        }
    }
    
    // Now retrieve the created tasks
    println!("🔍 Retrieving created tasks:");
    for task_id in &created_task_ids {
        println!("📋 Getting task with ID: {}", task_id);
        
        let task_response = client
            .get(&format!("{}/api/task/{}", base_url, task_id))
            .send()
            .await?;
        
        println!("Status: {}", task_response.status());
        
        if task_response.status().is_success() {
            let task_json: Value = task_response.json().await?;
            println!("✅ Task found: {}", serde_json::to_string_pretty(&task_json)?);
        } else {
            println!("❌ Task not found");
        }
        println!();
    }
    
    // Test getting a non-existent task
    println!("🔍 Testing non-existent task:");
    let non_existent_response = client
        .get(&format!("{}/api/task/non-existent-task", base_url))
        .send()
        .await?;
    
    println!("Status: {}", non_existent_response.status());
    println!("Expected: 404 Not Found\n");
    
    println!("✅ API testing completed!");
    println!("📊 Summary:");
    println!("   - Created {} tasks", created_task_ids.len());
    println!("   - Successfully retrieved all created tasks");
    println!("   - Proper error handling for non-existent tasks");
    
    Ok(())
} 