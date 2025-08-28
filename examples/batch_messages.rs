// examples/batch_messages.rs
use qstash::{BatchMessageBuilder, Destination, QStashClient, Result};
use serde::Serialize;
use std::env;

#[derive(Serialize)]
struct NotificationPayload {
    user_id: u32,
    message: String,
    priority: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let token = env::var("QSTASH_TOKEN").expect("QSTASH_TOKEN env var is required");

    // let client = QStashClient::new(token);
    let client = QStashClient::with_base_url(token, "http://localhost:8080/v2");

    // Simple batch with multiple destinations
    let response = client
        .batch()
        .builder()
        .add_json_message(
            &Destination::Url("https://api.service1.com/webhook".to_string()),
            &NotificationPayload {
                user_id: 123,
                message: "Welcome to our service!".to_string(),
                priority: "high".to_string(),
            },
        )
        .add_json_message(
            &Destination::Url("https://api.service2.com/webhook".to_string()),
            &NotificationPayload {
                user_id: 456,
                message: "Your order has been processed".to_string(),
                priority: "medium".to_string(),
            },
        )
        .publish()
        .await?;

    println!("Batch published {} messages", response.messages.len());
    for (i, msg) in response.messages.iter().enumerate() {
        println!("  Message {}: ID = {}", i + 1, msg.message_id);
    }

    // Advanced batch with custom configurations per message
    let mut batch_builder = client.batch().builder();

    // High priority message with immediate delivery
    let high_priority_msg = BatchMessageBuilder::new()
        .url("https://api.urgent.com/alerts")
        .json_body(&NotificationPayload {
            user_id: 789,
            message: "Critical system alert".to_string(),
            priority: "critical".to_string(),
        })
        .retries(5)
        .callback("https://api.urgent.com/callback")
        .build()?;

    batch_builder = batch_builder.add_message(high_priority_msg);

    // Delayed notification
    let delayed_msg = BatchMessageBuilder::new()
        .url("https://api.reminders.com/notify")
        .json_body(&NotificationPayload {
            user_id: 101,
            message: "Don't forget your appointment tomorrow".to_string(),
            priority: "low".to_string(),
        })
        .delay_minutes(30)
        .header("Reminder-Type", "appointment")
        .build()?;

    batch_builder = batch_builder.add_message(delayed_msg);

    // Custom retry logic message
    let retry_msg = BatchMessageBuilder::new()
        .url("https://api.external.com/process")
        .text_body("Process this data")
        .retries(3)
        .retry_delay("pow(2, retried) * 1000") // Exponential backoff
        .failure_callback("https://api.internal.com/failed")
        .build()?;

    batch_builder = batch_builder.add_message(retry_msg);

    let batch_response = batch_builder.publish().await?;

    println!(
        "Advanced batch sent {} messages",
        batch_response.messages.len()
    );
    for msg in batch_response.messages {
        println!("Published message: {}", msg.message_id);
        if let Some(url) = msg.url {
            println!("  -> Destination: {}", url);
        }
    }

    // Fan-out to multiple services with same payload
    let services = vec![
        "https://api.analytics.com/events",
        "https://api.logging.com/events",
        "https://api.backup.com/events",
    ];

    let event_data = serde_json::json!({
        "event": "user_signup",
        "user_id": 999,
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "metadata": {
            "source": "web_app",
            "campaign": "summer_promotion"
        }
    });

    let mut fanout_batch = client.batch().builder();
    for service_url in services {
        let msg = BatchMessageBuilder::new()
            .url(service_url)
            .json_body(&event_data)
            .header("Event-Source", "user_registration")
            .retries(2)
            .build()?;
        fanout_batch = fanout_batch.add_message(msg);
    }

    let fanout_response = fanout_batch.publish().await?;
    println!(
        "Fan-out batch sent to {} services",
        fanout_response.messages.len()
    );

    Ok(())
}
