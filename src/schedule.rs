use crate::{client::QStashClient, error::*, types::*};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleInfo {
    #[serde(rename = "scheduleId")]
    pub schedule_id: String,
    pub cron: String,
    pub destination: String,
    #[serde(rename = "createdAt")]
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone)]
pub struct Schedule {
    client: QStashClient,
}

impl Schedule {
    pub fn new(client: QStashClient) -> Self {
        Self { client }
    }

    pub fn builder(&self) -> ScheduleBuilder {
        ScheduleBuilder::new(self.client.clone())
    }

    pub async fn create<T: Serialize>(
        &self,
        destination: &Destination,
        cron: &str,
        body: Option<&T>,
    ) -> Result<ScheduleResponse> {
        let mut builder = self.builder().destination(destination.clone()).cron(cron);

        if let Some(body) = body {
            builder = builder.json_body(body);
        }

        builder.create().await
    }

    pub async fn list(&self) -> Result<Vec<ScheduleInfo>> {
        self.client.request(reqwest::Method::GET, "schedules").await
    }

    pub async fn get(&self, schedule_id: &str) -> Result<ScheduleInfo> {
        self.client
            .request(reqwest::Method::GET, &format!("schedules/{}", schedule_id))
            .await
    }

    pub async fn delete(&self, schedule_id: &str) -> Result<()> {
        self.client
            .request::<Value>(
                reqwest::Method::DELETE,
                &format!("schedules/{}", schedule_id),
            )
            .await?;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct ScheduleBuilder {
    client: QStashClient,
    destination: Option<Destination>,
    cron: Option<String>,
    body: Option<Value>,
    headers: HashMap<String, String>,
    retries: Option<u32>,
    callback: Option<String>,
    failure_callback: Option<String>,
    content_type: Option<String>,
}

impl ScheduleBuilder {
    pub fn new(client: QStashClient) -> Self {
        Self {
            client,
            destination: None,
            cron: None,
            body: None,
            headers: HashMap::new(),
            retries: None,
            callback: None,
            failure_callback: None,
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

    pub fn cron(mut self, cron: impl Into<String>) -> Self {
        self.cron = Some(cron.into());
        self
    }

    pub fn daily(self) -> Self {
        self.cron("0 0 * * *")
    }

    pub fn hourly(self) -> Self {
        self.cron("0 * * * *")
    }

    pub fn weekly(self) -> Self {
        self.cron("0 0 * * 0")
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

    pub fn retries(mut self, retries: u32) -> Self {
        self.retries = Some(retries);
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

    pub async fn create(self) -> Result<ScheduleResponse> {
        let instance = self.clone();
        let destination = instance
            .destination
            .ok_or_else(|| QStashError::InvalidConfig("destination is required".to_string()))?;
        let cron = instance
            .cron
            .ok_or_else(|| QStashError::InvalidConfig("cron is required".to_string()))?;

        let endpoint = format!("schedules/{}", destination.url());
        let mut headers = self.build_headers();
        headers.insert("Upstash-Cron".to_string(), cron);

        if let Some(content_type) = &self.content_type {
            headers.insert("Content-Type".to_string(), content_type.clone());
        }

        let body = self.body.unwrap_or(Value::Object(serde_json::Map::new()));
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

        if let Some(retries) = &self.retries {
            headers.insert("Upstash-Retries".to_string(), retries.to_string());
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
