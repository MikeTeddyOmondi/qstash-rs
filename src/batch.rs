use crate::{client::QStashClient, error::*, types::*};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize)]
pub struct BatchMessage {
    pub destination: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Value>,
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub headers: HashMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delay: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retries: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "retryDelay")]
    pub retry_delay: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callback: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "failureCallback")]
    pub failure_callback: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Batch {
    client: QStashClient,
}

impl Batch {
    pub fn new(client: QStashClient) -> Self {
        Self { client }
    }

    pub fn builder(&self) -> BatchBuilder {
        BatchBuilder::new(self.client.clone())
    }

    pub async fn publish(&self, messages: Vec<BatchMessage>) -> Result<BatchResponse> {
        self.client
            .request_with_body(reqwest::Method::POST, "batch", &messages)
            .await
    }
}

#[derive(Debug, Clone)]
pub struct BatchBuilder {
    client: QStashClient,
    messages: Vec<BatchMessage>,
}

impl BatchBuilder {
    pub fn new(client: QStashClient) -> Self {
        Self {
            client,
            messages: Vec::new(),
        }
    }

    pub fn add_message(mut self, message: BatchMessage) -> Self {
        self.messages.push(message);
        self
    }

    pub fn message(&mut self) -> BatchMessageBuilder {
        BatchMessageBuilder::new()
    }

    pub fn add_json_message<T: Serialize>(mut self, destination: &Destination, body: &T) -> Self {
        let message = BatchMessage {
            destination: destination.url().to_string(),
            body: Some(serde_json::to_value(body).unwrap()),
            headers: HashMap::new(),
            delay: None,
            retries: None,
            retry_delay: None,
            callback: None,
            failure_callback: None,
        };
        self.messages.push(message);
        self
    }

    pub async fn publish(self) -> Result<BatchResponse> {
        if self.messages.is_empty() {
            return Err(QStashError::InvalidConfig(
                "at least one message is required".to_string(),
            ));
        }
        self.client
            .request_with_body(reqwest::Method::POST, "batch", &self.messages)
            .await
    }
}

#[derive(Debug, Clone)]
pub struct BatchMessageBuilder {
    destination: Option<String>,
    body: Option<Value>,
    headers: HashMap<String, String>,
    delay: Option<String>,
    retries: Option<u32>,
    retry_delay: Option<String>,
    callback: Option<String>,
    failure_callback: Option<String>,
}

impl BatchMessageBuilder {
    pub fn new() -> Self {
        Self {
            destination: None,
            body: None,
            headers: HashMap::new(),
            delay: None,
            retries: None,
            retry_delay: None,
            callback: None,
            failure_callback: None,
        }
    }

    pub fn destination(mut self, destination: &Destination) -> Self {
        self.destination = Some(destination.url().to_string());
        self
    }

    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.destination = Some(url.into());
        self
    }

    pub fn url_group(mut self, group: impl Into<String>) -> Self {
        self.destination = Some(group.into());
        self
    }

    pub fn json_body<T: Serialize>(mut self, body: &T) -> Self {
        self.body = Some(serde_json::to_value(body).unwrap());
        self.headers
            .insert("Content-Type".to_string(), "application/json".to_string());
        self
    }

    pub fn text_body(mut self, body: &str) -> Self {
        self.body = Some(Value::String(body.to_string()));
        self.headers
            .insert("Content-Type".to_string(), "text/plain".to_string());
        self
    }

    pub fn header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        let key = key.into();
        let formatted_key = if key.starts_with("Upstash-") {
            key
        } else {
            format!("Upstash-Forward-{}", key)
        };
        self.headers.insert(formatted_key, value.into());
        self
    }

    pub fn headers(mut self, headers: Headers) -> Self {
        for (key, value) in headers {
            let formatted_key = if key.starts_with("Upstash-") {
                key
            } else {
                format!("Upstash-Forward-{}", key)
            };
            self.headers.insert(formatted_key, value);
        }
        self
    }

    pub fn delay(mut self, delay: impl Into<String>) -> Self {
        self.delay = Some(delay.into());
        self
    }

    pub fn delay_seconds(self, seconds: u64) -> Self {
        self.delay(format!("{}s", seconds))
    }

    pub fn delay_minutes(self, minutes: u64) -> Self {
        self.delay(format!("{}m", minutes))
    }

    pub fn retries(mut self, retries: u32) -> Self {
        self.retries = Some(retries);
        self
    }

    pub fn retry_delay(mut self, delay: impl Into<String>) -> Self {
        self.retry_delay = Some(delay.into());
        self
    }

    pub fn callback(mut self, url: impl Into<String>) -> Self {
        self.callback = Some(url.into());
        self
    }

    pub fn failure_callback(mut self, url: impl Into<String>) -> Self {
        self.failure_callback = Some(url.into());
        self
    }

    pub fn build(self) -> Result<BatchMessage> {
        let destination = self
            .destination
            .ok_or_else(|| QStashError::InvalidConfig("destination is required".to_string()))?;

        Ok(BatchMessage {
            destination,
            body: self.body,
            headers: self.headers,
            delay: self.delay,
            retries: self.retries,
            retry_delay: self.retry_delay,
            callback: self.callback,
            failure_callback: self.failure_callback,
        })
    }
}
