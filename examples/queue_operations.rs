// examples/queue_operations.rs
use qstash::{Destination, QStashClient, Result};
use serde::Serialize;
use std::env;

#[derive(Serialize)]
struct ProcessingTask {
    task_id: String,
    data: String,
    priority: u8,
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let token = env::var("QSTASH_TOKEN").expect("QSTASH_TOKEN env var is required");

    // let client = QStashClient::new(token);
    let client = QStashClient::with_base_url(token, "http://localhost:8080/v2");

    // Create a queue with custom parallelism
    let queue = client
        .queues()
        .builder("processing-queue")
        .parallelism(5) // Process up to 5 messages concurrently
        .create()
        .await?;

    println!("Created queue: processing-queue");

    // Enqueue tasks in FIFO order
    let tasks = vec![
        ProcessingTask {
            task_id: "task-001".to_string(),
            data: "Process user data batch 1".to_string(),
            priority: 1,
        },
        ProcessingTask {
            task_id: "task-002".to_string(),
            data: "Process user data batch 2".to_string(),
            priority: 2,
        },
        ProcessingTask {
            task_id: "task-003".to_string(),
            data: "Process user data batch 3".to_string(),
            priority: 1,
        },
    ];

    for task in &tasks {
        let response = queue
            .enqueue_json(
                &Destination::Url("https://api.processor.com/tasks".to_string()),
                task,
            )
            .await?;
        println!(
            "Enqueued task {} with message ID: {}",
            task.task_id, response.message_id
        );
    }

    // Using queue message builder for more control
    let response = queue
        .message()
        .url("https://api.processor.com/urgent")
        .json_body(&ProcessingTask {
            task_id: "urgent-001".to_string(),
            data: "Critical processing task".to_string(),
            priority: 10,
        })
        .header("Task-Type", "critical")
        .retries(5)
        .callback("https://api.processor.com/callback")
        .enqueue()
        .await?;

    println!("Enqueued urgent task with ID: {}", response.message_id);

    // Get queue information
    let queue_info = queue.get().await?;
    println!("Queue info:");
    println!("  Name: {}", queue_info.name);
    println!("  Parallelism: {}", queue_info.parallelism);
    println!("  Lag: {} messages", queue_info.lag);
    println!("  Created: {}", queue_info.created_at);

    // Working with existing queue
    let existing_queue = client.queue("email-queue");

    // Create if it doesn't exist
    let _email_queue = client
        .queues()
        .builder("email-queue")
        .parallelism(10)
        .create()
        .await
        .unwrap_or(existing_queue);

    // Enqueue email tasks
    let emails = vec![
        ("user1@example.com", "Welcome Email"),
        ("user2@example.com", "Password Reset"),
        ("user3@example.com", "Weekly Newsletter"),
    ];

    let email_queue = client.queue("email-queue");
    for (email, subject) in emails {
        let email_task = serde_json::json!({
            "to": email,
            "subject": subject,
            "template": "default",
            "timestamp": chrono::Utc::now().to_rfc3339()
        });

        email_queue
            .message()
            .url("https://api.emailservice.com/send")
            .json_body(&email_task)
            .delay_seconds(30) // Space out emails by 30 seconds
            .header("Email-Service", "sendgrid")
            .enqueue()
            .await?;
    }

    // List all queues
    let all_queues = client.queues().list().await?;
    println!("\nAll queues:");
    for queue_info in all_queues {
        println!(
            "  {}: {} parallelism, {} lag",
            queue_info.name, queue_info.parallelism, queue_info.lag
        );
    }

    // Queue management operations
    println!("\nPausing processing queue...");
    let processing_queue = client.queue("processing-queue");
    processing_queue.pause().await?;

    // Simulate some time passing
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

    println!("Resuming processing queue...");
    processing_queue.resume().await?;

    // Batch enqueue to queue (using regular batch with queue parameter)
    println!("\nBatch enqueuing to priority-queue...");

    // First create the priority queue
    client
        .queues()
        .builder("priority-queue")
        .parallelism(3)
        .create()
        .await?;

    let priority_tasks = vec![
        serde_json::json!({"task": "high_priority_1", "level": "high"}),
        serde_json::json!({"task": "high_priority_2", "level": "high"}),
        serde_json::json!({"task": "medium_priority_1", "level": "medium"}),
    ];

    // Note: Direct batch enqueue to queue would require API extension
    // For now, we enqueue individually
    let priority_queue = client.queue("priority-queue");
    for task in priority_tasks {
        priority_queue
            .message()
            .url("https://api.priority.com/process")
            .json_body(&task)
            .enqueue()
            .await?;
    }

    println!("Queue operations completed successfully!");

    Ok(())
}
