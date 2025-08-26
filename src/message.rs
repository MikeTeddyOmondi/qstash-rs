use crate::{client::QStashClient, error::*, types::*};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Message {
    client: QStashClient,
}

impl Message {
    pub fn new(client: QStashClient) -> Self {
        Self { client }
    }

    pub fn builder(&self) -> MessageBuilder {
        MessageBuilder::new(self.client.clone())
    }

    pub async fn publish_json<T: Serialize>(
        &self,
        destination: &Destination,
        body: &T,
    ) -> Result<PublishResponse> {
        self.builder()
            .destination(destination.clone())
            .json_body(body)
            .publish()
            .await
    }

    pub async fn publish_text(
        &self,
        destination: &Destination,
        body: &str,
    ) -> Result<PublishResponse> {
        self.builder()
            .destination(destination.clone())
            .text_body(body)
            .publish()
            .await
    }

    pub async fn enqueue_json<T: Serialize>(
        &self,
        queue: &str,
        destination: &Destination,
        body: &T,
    ) -> Result<PublishResponse> {
        self.builder()
            .queue(queue)
            .destination(destination.clone())
            .json_body(body)
            .enqueue()
            .await
    }
}

#[derive(Debug, Clone)]
pub struct MessageBuilder {
    client: QStashClient,
    destination: Option<Destination>,
    body: Option<Value>,
    headers: HashMap<String, String>,
    delay: Option<String>,
    retries: Option<u32>,
    retry_delay: Option<String>,
    callback: Option<String>,
    failure_callback: Option<String>,
    queue: Option<String>,
    content_type: Option<String>,
}

impl MessageBuilder {
    pub fn new(client: QStashClient) -> Self {
        Self {
            client,
            destination: None,
            body: None,
            headers: HashMap::new(),
            delay: None,
            retries: None,
            retry_delay: None,
            callback: None,
            failure_callback: None,
            queue: None,
            content_type: None,
        }
    }

    pub fn destination(mut self, destination: Destination) -> Self {
        self.destination = Some(destination);
        self
    }

    pub fn url(self, url: impl Into<String>) -> Self {
        self.destination(Destination::Url(url.into()))
    }

    pub fn url_group(self, group: impl Into<String>) -> Self {
        self.destination(Destination::UrlGroup(group.into()))
    }

    pub fn json_body<T: Serialize>(mut self, body: &T) -> Self {
        self.body = Some(serde_json::to_value(body).unwrap());
        self.content_type = Some("application/json".to_string());
        self
    }

    pub fn text_body(mut self, body: &str) -> Self {
        self.body = Some(Value::String(body.to_string()));
        self.content_type = Some("text/plain".to_string());
        self
    }

    pub fn header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.insert(key.into(), value.into());
        self
    }

    pub fn headers(mut self, headers: Headers) -> Self {
        self.headers.extend(headers);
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

    pub fn queue(mut self, queue: impl Into<String>) -> Self {
        self.queue = Some(queue.into());
        self
    }

    pub fn content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
        self
    }

    pub async fn publish(self) -> Result<PublishResponse> {
        let instance = self.clone();
        let destination = instance
            .destination
            .ok_or_else(|| QStashError::InvalidConfig("destination is required".to_string()))?;
        let body = instance
            .body
            .ok_or_else(|| QStashError::InvalidConfig("body is required".to_string()))?;

        let endpoint = format!("publish/{}", destination.url());
        let mut headers = self.build_headers();

        if let Some(content_type) = &self.content_type {
            headers.insert("Content-Type".to_string(), content_type.clone());
        }

        self.client
            .request_with_headers(
                reqwest::Method::POST,
                &endpoint,
                Some(&body),
                Some(&headers),
            )
            .await
    }

    pub async fn enqueue(self) -> Result<PublishResponse> {
        let instance = self.clone();
        let queue = instance
            .queue
            .ok_or_else(|| QStashError::InvalidConfig("queue is required".to_string()))?;
        let destination = instance
            .destination
            .ok_or_else(|| QStashError::InvalidConfig("destination is required".to_string()))?;
        let body = instance
            .body
            .ok_or_else(|| QStashError::InvalidConfig("body is required".to_string()))?;

        let endpoint = format!("enqueue/{}/{}", queue, destination.url());
        let mut headers = self.build_headers();

        if let Some(content_type) = &self.content_type {
            headers.insert("Content-Type".to_string(), content_type.clone());
        }

        self.client
            .request_with_headers(
                reqwest::Method::POST,
                &endpoint,
                Some(&body),
                Some(&headers),
            )
            .await
    }

    fn build_headers(&self) -> Headers {
        let mut headers = self.headers.clone();

        if let Some(delay) = &self.delay {
            headers.insert("Upstash-Delay".to_string(), delay.clone());
        }
        if let Some(retries) = &self.retries {
            headers.insert("Upstash-Retries".to_string(), retries.to_string());
        }
        if let Some(retry_delay) = &self.retry_delay {
            headers.insert("Upstash-Retry-Delay".to_string(), retry_delay.clone());
        }
        if let Some(callback) = &self.callback {
            headers.insert("Upstash-Callback".to_string(), callback.clone());
        }
        if let Some(failure_callback) = &self.failure_callback {
            headers.insert(
                "Upstash-Failure-Callback".to_string(),
                failure_callback.clone(),
            );
        }

        for (key, value) in &self.headers {
            if !key.starts_with("Upstash-") {
                headers.insert(format!("Upstash-Forward-{}", key), value.clone());
            }
        }

        headers
    }
}
