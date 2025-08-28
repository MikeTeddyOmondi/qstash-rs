// examples/basic_publish.rs
use qstash::{Destination, QStashClient, Result};
use serde::Serialize;
use std::env;

#[derive(Serialize)]
struct Payload {
    message: String,
    timestamp: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let token = env::var("QSTASH_TOKEN").expect("QSTASH_TOKEN env var is required");

    // let client = QStashClient::new(token);
    let client = QStashClient::with_base_url(token, "http://localhost:8080/v2");

    let payload = Payload {
        message: "Hello from Rust!".to_string(),
        timestamp: chrono::Utc::now().timestamp() as u64,
    };

    // Simple JSON publish
    let response = client
        .message()
        .publish_json(
            &Destination::Url("https://httpbin.org/post".to_string()),
            &payload,
        )
        .await?;

    println!("Message published with ID: {}", response.message_id);

    // Using builder pattern for more control
    let response = client
        .message()
        .builder()
        .url("https://httpbin.org/post")
        .json_body(&payload)
        .delay_minutes(5)
        .retries(3)
        .header("Custom-Header", "custom-value")
        .callback("https://httpbin.org/callback")
        .publish()
        .await?;

    println!("Delayed message published with ID: {}", response.message_id);

    // Text message
    client
        .message()
        .publish_text(
            &Destination::Url("https://httpbin.org/post".to_string()),
            "Simple text message",
        )
        .await?;

    // URL Group example
    client
        .message()
        .publish_json(&Destination::UrlGroup("my-url-group".to_string()), &payload)
        .await?;

    Ok(())
}
