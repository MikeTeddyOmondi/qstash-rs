// tests/integration_tests.rs
use qstash::{BatchMessageBuilder, Destination, QStashClient, Result};
use serde::Serialize;
use std::env;

#[derive(Serialize, Debug)]
struct TestPayload {
    message: String,
    timestamp: u64,
    test_id: String,
}

fn get_test_client() -> QStashClient {
    let token = env::var("QSTASH_TOKEN")
        .expect("QSTASH_TOKEN environment variable is required for integration tests");

    // QStashClient::new(token)
    QStashClient::with_base_url(token, "http://localhost:8080/v2")
}

fn test_payload(id: &str) -> TestPayload {
    TestPayload {
        message: format!("Test message {}", id),
        timestamp: chrono::Utc::now().timestamp() as u64,
        test_id: id.to_string(),
    }
}

#[tokio::test]
#[ignore] // Run with: cargo test --ignored
async fn test_basic_publish() -> Result<()> {
    let client = get_test_client();
    let payload = test_payload("basic");

    let response = client
        .message()
        .publish_json(
            &Destination::Url("https://httpbin.org/post".to_string()),
            &payload,
        )
        .await?;

    assert!(!response.message_id.is_empty());
    println!("✓ Basic publish successful: {}", response.message_id);
    Ok(())
}

#[tokio::test]
#[ignore]
async fn test_message_with_options() -> Result<()> {
    let client = get_test_client();
    let payload = test_payload("options");

    let response = client
        .message()
        .builder()
        .url("https://httpbin.org/post")
        .json_body(&payload)
        .delay_seconds(10)
        .retries(3)
        .header("Test-Header", "test-value")
        .callback("https://httpbin.org/callback")
        .publish()
        .await?;

    assert!(!response.message_id.is_empty());
    println!("✓ Message with options successful: {}", response.message_id);
    Ok(())
}

#[tokio::test]
#[ignore]
async fn test_text_message() -> Result<()> {
    let client = get_test_client();

    let response = client
        .message()
        .publish_text(
            &Destination::Url("https://httpbin.org/post".to_string()),
            "Hello from Rust QStash client!",
        )
        .await?;

    assert!(!response.message_id.is_empty());
    println!("✓ Text message successful: {}", response.message_id);
    Ok(())
}

#[tokio::test]
#[ignore]
async fn test_schedule_operations() -> Result<()> {
    let client = get_test_client();
    let payload = test_payload("schedule");

    // Create a schedule
    let schedule_response = client
        .schedule()
        .builder()
        .url("https://httpbin.org/post")
        .cron("*/5 * * * *") // Every 5 minutes
        .json_body(&payload)
        .create()
        .await?;

    assert!(!schedule_response.schedule_id.is_empty());
    let schedule_id = schedule_response.schedule_id;
    println!("✓ Schedule created: {}", schedule_id);

    // List schedules
    let schedules = client.schedule().list().await?;
    let found = schedules.iter().any(|s| s.schedule_id == schedule_id);
    assert!(found, "Schedule should be in the list");
    println!("✓ Schedule found in list");

    // Get specific schedule
    let schedule_details = client.schedule().get(&schedule_id).await?;
    assert_eq!(schedule_details.schedule_id, schedule_id);
    println!("✓ Schedule details retrieved");

    // Delete schedule
    client.schedule().delete(&schedule_id).await?;
    println!("✓ Schedule deleted: {}", schedule_id);

    Ok(())
}

#[tokio::test]
#[ignore]
async fn test_batch_operations() -> Result<()> {
    let client = get_test_client();

    // Simple batch
    let response = client
        .batch()
        .builder()
        .add_json_message(
            &Destination::Url("https://httpbin.org/post".to_string()),
            &test_payload("batch1"),
        )
        .add_json_message(
            &Destination::Url("https://httpbin.org/post".to_string()),
            &test_payload("batch2"),
        )
        .publish()
        .await?;

    assert_eq!(response.messages.len(), 2);
    for msg in &response.messages {
        assert!(!msg.message_id.is_empty());
    }
    println!(
        "✓ Simple batch successful: {} messages",
        response.messages.len()
    );

    // Advanced batch with different configurations
    let msg1 = BatchMessageBuilder::new()
        .url("https://httpbin.org/post")
        .json_body(&test_payload("advanced1"))
        .retries(5)
        .header("Batch-Type", "advanced")
        .build()?;

    let msg2 = BatchMessageBuilder::new()
        .url("https://httpbin.org/post")
        .text_body("Advanced batch text message")
        .delay_seconds(30)
        .build()?;

    let advanced_response = client
        .batch()
        .builder()
        .add_message(msg1)
        .add_message(msg2)
        .publish()
        .await?;

    assert_eq!(advanced_response.messages.len(), 2);
    println!(
        "✓ Advanced batch successful: {} messages",
        advanced_response.messages.len()
    );

    Ok(())
}

#[tokio::test]
#[ignore]
async fn test_queue_operations() -> Result<()> {
    let client = get_test_client();
    let queue_name = format!("test-queue-{}", chrono::Utc::now().timestamp());

    // Create queue
    let queue = client
        .queues()
        .builder(&queue_name)
        .parallelism(3)
        .create()
        .await?;

    println!("✓ Queue created: {}", queue_name);

    // Enqueue messages
    let payload1 = test_payload("queue1");
    let response1 = queue
        .enqueue_json(
            &Destination::Url("https://httpbin.org/post".to_string()),
            &payload1,
        )
        .await?;

    assert!(!response1.message_id.is_empty());
    println!("✓ Message enqueued: {}", response1.message_id);

    // Enqueue with builder
    let response2 = queue
        .message()
        .url("https://httpbin.org/post")
        .json_body(&test_payload("queue2"))
        .header("Queue-Message", "true")
        .enqueue()
        .await?;

    assert!(!response2.message_id.is_empty());
    println!("✓ Message enqueued with builder: {}", response2.message_id);

    // Get queue info
    let queue_info = queue.get().await?;
    assert_eq!(queue_info.name, queue_name);
    assert_eq!(queue_info.parallelism, 3);
    println!(
        "✓ Queue info retrieved: parallelism={}",
        queue_info.parallelism
    );

    // Test pause/resume
    queue.pause().await?;
    println!("✓ Queue paused");

    queue.resume().await?;
    println!("✓ Queue resumed");

    // List queues
    let queues = client.queues().list().await?;
    let found = queues.iter().any(|q| q.name == queue_name);
    assert!(found, "Queue should be in the list");
    println!("✓ Queue found in list");

    // Delete queue
    queue.delete().await?;
    println!("✓ Queue deleted: {}", queue_name);

    Ok(())
}

#[tokio::test]
#[ignore]
async fn test_logs() -> Result<()> {
    let client = get_test_client();

    // Publish a message first
    let payload = test_payload("logs");
    let response = client
        .message()
        .publish_json(
            &Destination::Url("https://httpbin.org/post".to_string()),
            &payload,
        )
        .await?;

    // Wait a bit for the message to be processed
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

    // Get logs
    let logs = client.logs().await?;
    assert!(
        !logs.events.is_empty(),
        "Should have at least one log entry"
    );

    // Check if our message is in the logs
    let found = logs
        .events
        .iter()
        .any(|event| event.message_id == response.message_id);
    if found {
        println!("✓ Message found in logs: {}", response.message_id);
    } else {
        println!(
            "⚠ Message not yet in logs (may take time): {}",
            response.message_id
        );
    }

    println!("✓ Logs retrieved: {} entries", logs.events.len());
    Ok(())
}

#[tokio::test]
#[ignore]
async fn test_error_handling() -> Result<()> {
    let client = get_test_client();

    // Test invalid URL
    let result = client
        .message()
        .publish_text(&Destination::Url("not-a-valid-url".to_string()), "test")
        .await;

    match result {
        Err(qstash::QStashError::Api { status, .. }) => {
            println!("✓ API error caught correctly: status {}", status);
        }
        Err(e) => {
            println!("✓ Error caught: {}", e);
        }
        Ok(_) => {
            panic!("Expected error for invalid URL");
        }
    }

    Ok(())
}

// Helper function to run all integration tests
#[tokio::test]
#[ignore]
async fn run_all_integration_tests() -> Result<()> {
    println!("🧪 Running QStash integration tests...\n");

    test_basic_publish()?;
    println!();

    test_message_with_options()?;
    println!();

    test_text_message()?;
    println!();

    test_schedule_operations()?;
    println!();

    test_batch_operations()?;
    println!();

    test_queue_operations()?;
    println!();

    test_logs()?;
    println!();

    test_error_handling()?;
    println!();

    println!("✅ All integration tests passed!");
    Ok(())
}
