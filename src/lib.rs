pub mod batch;
pub mod client;
pub mod error;
pub mod message;
pub mod queue;
pub mod schedule;
pub mod types;

pub use batch::{Batch, BatchBuilder, BatchMessage, BatchMessageBuilder};
pub use client::QStashClient;
pub use error::{QStashError, Result};
pub use message::{Message, MessageBuilder};
pub use queue::{Queue, QueueBuilder, QueueInfo, QueueManager};
pub use schedule::{Schedule, ScheduleBuilder, ScheduleInfo};
pub use types::*;

impl QStashClient {
    pub fn message(&self) -> Message {
        Message::new(self.clone())
    }

    pub fn schedule(&self) -> Schedule {
        Schedule::new(self.clone())
    }

    pub fn queue(&self, name: impl Into<String>) -> Queue {
        Queue::new(self.clone(), name)
    }

    pub fn queues(&self) -> QueueManager {
        QueueManager::new(self.clone())
    }

    pub fn batch(&self) -> Batch {
        Batch::new(self.clone())
    }
}

// unit tests
#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Destination;

    #[test]
    fn test_client_creation() {
        let client = QStashClient::new("test-token");
        assert_eq!(client.token(), "test-token");
    }

    #[test]
    fn test_client_with_custom_base_url() {
        let client = QStashClient::with_base_url("token", "https://custom.example.com");
        assert_eq!(client.token(), "token");
    }

    #[test]
    fn test_destination_url() {
        let dest = Destination::Url("https://example.com".to_string());
        assert_eq!(dest.url(), "https://example.com");
    }

    #[test]
    fn test_destination_url_group() {
        let dest = Destination::UrlGroup("my-group".to_string());
        assert_eq!(dest.url(), "my-group");
    }

    #[test]
    fn test_message_builder() {
        let client = QStashClient::new("test");
        let builder = client.message().builder();

        let _builder = builder
            .url("https://example.com")
            .delay_seconds(30)
            .retries(5);

        // Test that builder can be constructed without errors
        assert!(true); // If we get here, the builder worked
    }

    #[test]
    fn test_schedule_builder() {
        let client = QStashClient::new("test");
        let builder = client.schedule().builder();

        let _builder = builder.url("https://example.com").daily().retries(3);

        assert!(true);
    }

    #[test]
    fn test_queue_creation() {
        let client = QStashClient::new("test");
        let _queue = client.queue("test-queue");
        // Queue should be created without error
        assert!(true);
    }

    #[test]
    fn test_batch_message_builder() -> Result<()> {
        use crate::batch::BatchMessageBuilder;

        let msg = BatchMessageBuilder::new()
            .url("https://example.com")
            .delay_seconds(60)
            .retries(3)
            .header("Custom", "value")
            .build()?;

        assert_eq!(msg.destination, "https://example.com");
        assert_eq!(msg.delay, Some("60s".to_string()));
        assert_eq!(msg.retries, Some(3));

        Ok(())
    }

    #[test]
    fn test_batch_message_builder_missing_destination() {
        use crate::batch::BatchMessageBuilder;

        let result = BatchMessageBuilder::new().delay_seconds(60).build();

        assert!(result.is_err());
        match result {
            Err(QStashError::InvalidConfig(msg)) => {
                assert!(msg.contains("destination is required"));
            }
            _ => panic!("Expected InvalidConfig error"),
        }
    }

    #[test]
    fn test_error_display() {
        let error = QStashError::InvalidToken;
        assert_eq!(error.to_string(), "Invalid token");

        let error = QStashError::InvalidConfig("test error".to_string());
        assert_eq!(error.to_string(), "Invalid configuration: test error");

        let error = QStashError::Api {
            status: 400,
            message: "Bad Request".to_string(),
        };
        assert_eq!(error.to_string(), "API error: 400 - Bad Request");
    }

    #[tokio::test]
    async fn test_client_methods_exist() {
        let client = QStashClient::new("test");

        // Test that all main methods are accessible
        let _message = client.message();
        let _schedule = client.schedule();
        let _queue = client.queue("test");
        let _queues = client.queues();
        let _batch = client.batch();
    }

    mod message_tests {
        use super::*;
        use serde_json::json;

        #[test]
        fn test_message_builder_json_body() {
            let client = QStashClient::new("test");
            let data = json!({"test": "value"});

            let _builder = client
                .message()
                .builder()
                .url("https://example.com")
                .json_body(&data);

            // Should build without error
            assert!(true);
        }

        #[test]
        fn test_message_builder_text_body() {
            let client = QStashClient::new("test");

            let _builder = client
                .message()
                .builder()
                .url("https://example.com")
                .text_body("Hello World");

            assert!(true);
        }

        #[test]
        fn test_message_builder_delays() {
            let client = QStashClient::new("test");

            let _builder = client
                .message()
                .builder()
                .url("https://example.com")
                .delay_seconds(30)
                .delay_minutes(5)
                .delay("2h");

            assert!(true);
        }
    }

    mod schedule_tests {
        use super::*;

        #[test]
        fn test_schedule_builder_presets() {
            let client = QStashClient::new("test");

            // Test preset cron expressions
            let _daily = client.schedule().builder().daily();
            let _hourly = client.schedule().builder().hourly();
            let _weekly = client.schedule().builder().weekly();

            // All should build without error
            assert!(true);
        }

        #[test]
        fn test_schedule_builder_custom_cron() {
            let client = QStashClient::new("test");

            let _builder = client
                .schedule()
                .builder()
                .cron("*/15 * * * *") // Every 15 minutes
                .url("https://example.com");

            assert!(true);
        }
    }

    mod queue_tests {
        use super::*;

        #[test]
        fn test_queue_builder() {
            let client = QStashClient::new("test");

            let _builder = client.queues().builder("test-queue").parallelism(10);

            assert!(true);
        }

        #[test]
        fn test_queue_message_builder() {
            let client = QStashClient::new("test");
            let queue = client.queue("test-queue");

            let _builder = queue.message().url("https://example.com").retries(5);

            assert!(true);
        }
    }

    mod batch_tests {
        use super::*;
        use crate::batch::BatchMessageBuilder;

        #[test]
        fn test_batch_builder() {
            let client = QStashClient::new("test");
            let data = serde_json::json!({"test": "data"});

            let _builder = client
                .batch()
                .builder()
                .add_json_message(&Destination::Url("https://example.com".to_string()), &data);

            assert!(true);
        }

        #[test]
        fn test_batch_message_builder_headers() -> Result<()> {
            let msg = BatchMessageBuilder::new()
                .url("https://example.com")
                .header("Authorization", "Bearer token")
                .header("Custom-Header", "value")
                .build()?;

            // Headers should be prefixed with Upstash-Forward-
            assert!(msg.headers.contains_key("Upstash-Forward-Authorization"));
            assert!(msg.headers.contains_key("Upstash-Forward-Custom-Header"));

            Ok(())
        }

        #[test]
        fn test_batch_message_builder_retry_config() -> Result<()> {
            let msg = BatchMessageBuilder::new()
                .url("https://example.com")
                .retries(5)
                .retry_delay("pow(2, retried) * 1000")
                .build()?;

            assert_eq!(msg.retries, Some(5));
            assert_eq!(msg.retry_delay, Some("pow(2, retried) * 1000".to_string()));

            Ok(())
        }

        #[test]
        fn test_batch_message_builder_callbacks() -> Result<()> {
            let msg = BatchMessageBuilder::new()
                .url("https://example.com")
                .callback("https://example.com/callback")
                .failure_callback("https://example.com/failure")
                .build()?;

            assert_eq!(
                msg.callback,
                Some("https://example.com/callback".to_string())
            );
            assert_eq!(
                msg.failure_callback,
                Some("https://example.com/failure".to_string())
            );

            Ok(())
        }
    }

    mod error_tests {
        use serde::ser::Error;

        use super::*;

        #[test]
        fn test_error_from_conversions() {
            // Test that errors convert correctly
            let json_error = serde_json::Error::custom("test");
            let qstash_error: QStashError = json_error.into();

            match qstash_error {
                QStashError::Json(_) => assert!(true),
                _ => panic!("Should be Json error"),
            }
        }

        #[test]
        fn test_result_type() {
            fn returns_result() -> Result<String> {
                Ok("success".to_string())
            }

            let result = returns_result();
            assert!(result.is_ok());
            assert_eq!(result.unwrap(), "success");
        }
    }
}
