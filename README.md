# QStash Rust Client

A modern, async Rust client library for [Upstash QStash](https://upstash.com/docs/qstash), providing message queuing, scheduling, and HTTP request orchestration.

## Features

- 🚀 **Async/await support** with Tokio
- 🔧 **Builder pattern** for fluent API usage
- 📦 **Message publishing** to URLs and URL groups
- ⏰ **Scheduled messages** with cron expressions
- 🔄 **FIFO queues** for ordered processing
- 📨 **Batch operations** for efficient bulk messaging
- ⚡ **Retry logic** with exponential backoff
- 🔗 **Callbacks** for delivery confirmations
- 🏷️ **Custom headers** and content types
- 📊 **Comprehensive logging** and error handling

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
qstash = "0.1.0"
tokio = { version = "1.0", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
```

## Quick Start

```rust
use qstash::{QStashClient, Destination};
use serde::Serialize;

#[derive(Serialize)]
struct MyMessage {
    text: String,
    timestamp: u64,
}

#[tokio::main]
async fn main() -> qstash::Result<()> {
    let client = QStashClient::new("your-qstash-token");

    let message = MyMessage {
        text: "Hello from Rust!".to_string(),
        timestamp: 1234567890,
    };

    let response = client
        .message()
        .publish_json(&Destination::Url("https://httpbin.org/post".to_string()), &message)
        .await?;

    println!("Published message: {}", response.message_id);
    Ok(())
}
```

## Usage Examples

### Basic Message Publishing

```rust
use qstash::{QStashClient, Destination};

let client = QStashClient::new("token");

// Simple JSON message
client.message()
    .publish_json(&Destination::Url("https://example.com".to_string()), &data)
    .await?;

// Text message
client.message()
    .publish_text(&Destination::Url("https://example.com".to_string()), "Hello!")
    .await?;

// URL Group (fan-out)
client.message()
    .publish_json(&Destination::UrlGroup("my-group".to_string()), &data)
    .await?;
```

### Advanced Message Configuration

```rust
let response = client.message()
    .builder()
    .url("https://api.example.com/webhook")
    .json_body(&payload)
    .delay_minutes(30)                    // Delay delivery by 30 minutes
    .retries(5)                          // Retry up to 5 times
    .retry_delay("pow(2, retried) * 1000") // Exponential backoff
    .header("Authorization", "Bearer token")
    .callback("https://api.example.com/callback")
    .failure_callback("https://api.example.com/failed")
    .publish()
    .await?;
```

### Scheduled Messages

```rust
// Daily at 9 AM
client.schedule()
    .create(
        &Destination::Url("https://api.example.com/daily".to_string()),
        "0 9 * * *",
        Some(&task_data)
    )
    .await?;

// Using builder with presets
let schedule = client.schedule()
    .builder()
    .url("https://api.example.com/weekly")
    .weekly()                    // Preset for weekly execution
    .json_body(&report_data)
    .retries(3)
    .create()
    .await?;

// List and manage schedules
let schedules = client.schedule().list().await?;
client.schedule().delete(&schedule.schedule_id).await?;
```

### FIFO Queues

```rust
// Create a queue with custom parallelism
let queue = client.queues()
    .builder("processing-queue")
    .parallelism(5)
    .create()
    .await?;

// Enqueue messages in FIFO order
queue.enqueue_json(
    &Destination::Url("https://api.example.com/process".to_string()),
    &task_data
).await?;

// Advanced queue message configuration
queue.message()
    .url("https://api.example.com/urgent")
    .json_body(&urgent_task)
    .header("Priority", "high")
    .retries(5)
    .enqueue()
    .await?;

// Queue management
queue.pause().await?;
queue.resume().await?;
let info = queue.get().await?;
```

### Batch Operations

```rust
// Simple batch to multiple destinations
let response = client.batch()
    .builder()
    .add_json_message(&Destination::Url("https://api1.com".to_string()), &data1)
    .add_json_message(&Destination::Url("https://api2.com".to_string()), &data2)
    .publish()
    .await?;

// Advanced batch with per-message configuration
use qstash::BatchMessageBuilder;

let msg1 = BatchMessageBuilder::new()
    .url("https://urgent.com/api")
    .json_body(&urgent_data)
    .retries(5)
    .callback("https://example.com/callback")
    .build()?;

let msg2 = BatchMessageBuilder::new()
    .url("https://delayed.com/api")
    .json_body(&delayed_data)
    .delay_minutes(60)
    .retry_delay("1000 * (1 + retried)")  // Linear backoff
    .build()?;

client.batch()
    .builder()
    .add_message(msg1)
    .add_message(msg2)
    .publish()
    .await?;
```

### Error Handling

```rust
use qstash::{QStashError, Result};

match client.message().publish_json(&destination, &data).await {
    Ok(response) => println!("Success: {}", response.message_id),
    Err(QStashError::Api { status, message }) => {
        eprintln!("API Error {}: {}", status, message);
    },
    Err(QStashError::Http(e)) => {
        eprintln!("HTTP Error: {}", e);
    },
    Err(e) => eprintln!("Other error: {}", e),
}
```

### Logging and Monitoring

```rust
// Get message logs
let logs = client.logs().await?;
for event in logs.events {
    println!("Message {}: {} -> {}",
        event.message_id, event.state, event.url);
}

// Paginate through logs
let mut cursor = None;
loop {
    let logs = if let Some(c) = cursor {
        client.logs_with_cursor(&c).await?
    } else {
        client.logs().await?
    };

    // Process logs...

    if logs.cursor.is_none() { break; }
    cursor = logs.cursor;
}
```

## Configuration

### Environment Variables

```bash
export QSTASH_TOKEN="your-qstash-token-here"
```

### Custom Base URL

```rust
let client = QStashClient::with_base_url("token", "https://custom-qstash.com/v2");
```

## Retry Strategies

QStash supports mathematical expressions for custom retry delays:

```rust
client.message()
    .builder()
    .url("https://example.com")
    .json_body(&data)
    .retries(5)
    .retry_delay("pow(2, retried) * 1000")  // Exponential: 1s, 2s, 4s, 8s, 16s
    .publish()
    .await?;
```

**Available Functions:**

- `pow(base, exponent)` - Power function
- `sqrt(x)` - Square root
- `abs(x)` - Absolute value
- `exp(x)` - Exponential
- `floor(x)`, `ceil(x)`, `round(x)` - Rounding functions
- `min(a, b)`, `max(a, b)` - Min/max functions

**Common Patterns:**

- Fixed delay: `"5000"` (5 seconds)
- Linear backoff: `"1000 * (1 + retried)"`
- Exponential backoff: `"pow(2, retried) * 1000"`
- Exponential with cap: `"min(30000, pow(2, retried) * 1000)"`

## Content Types

The library automatically sets appropriate content types:

```rust
// JSON (application/json)
builder.json_body(&struct_data);

// Text (text/plain)
builder.text_body("plain text message");

// Custom content type
builder
    .text_body("<?xml version='1.0'?><root/>")
    .content_type("application/xml");
```

## Headers

Custom headers are automatically prefixed with `Upstash-Forward-`:

```rust
builder
    .header("Authorization", "Bearer token")     // -> Upstash-Forward-Authorization
    .header("Custom-Header", "value")           // -> Upstash-Forward-Custom-Header
    .headers(custom_headers_map);
```

## URL Groups

URL Groups enable fan-out messaging to multiple endpoints:

```rust
// Publish to all endpoints in the group
client.message()
    .publish_json(&Destination::UrlGroup("notification-services".to_string()), &alert)
    .await?;

// Works with all message types
client.schedule()
    .builder()
    .url_group("daily-reports")
    .daily()
    .json_body(&report)
    .create()
    .await?;
```

## Examples

Run the examples:

```bash
# Set your token
export QSTASH_TOKEN="your-token-here"

# Basic publishing
cargo run --example basic_publish

# Scheduled messages
cargo run --example scheduled_messages

# Batch operations
cargo run --example batch_messages

# Queue operations
cargo run --example queue_operations
```

## Error Types

```rust
pub enum QStashError {
    Http(reqwest::Error),           // HTTP request errors
    Json(serde_json::Error),        // JSON serialization errors
    Url(url::ParseError),           // URL parsing errors
    Api { status: u16, message: String }, // QStash API errors
    InvalidToken,                   // Authentication errors
    InvalidConfig(String),          // Configuration errors
    RateLimit,                      // Rate limiting errors
}
```

## Testing

```bash
# Run tests
cargo test

# Run with integration tests (requires QSTASH_TOKEN)
QSTASH_TOKEN="your-token" cargo test --features integration-tests
```

## License

Licensed under either of:

- Apache License, Version 2.0
- MIT License

## Contributing

1. Fork the repository
2. Create a feature branch
3. Add tests for new functionality
4. Ensure all tests pass
5. Submit a pull request

## Links

- [QStash Documentation](https://upstash.com/docs/qstash)
- [API Reference](https://upstash.com/docs/qstash/api)
- [Crate Documentation](https://docs.rs/qstash)

---
