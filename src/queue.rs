use crate::{client::QStashClient, error::*, message::MessageBuilder, types::*};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueInfo {
    pub name: String,
    #[serde(rename = "createdAt")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    #[serde(rename = "updatedAt")]
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub parallelism: u32,
    pub lag: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueStats {
    pub name: String,
    pub parallelism: u32,
    pub lag: u32,
    #[serde(rename = "totalMessages")]
    pub total_messages: u64,
    #[serde(rename = "pendingMessages")]
    pub pending_messages: u32,
    #[serde(rename = "inFlightMessages")]
    pub in_flight_messages: u32,
    pub paused: bool,
}

#[derive(Debug, Clone)]
pub struct Queue {
    client: QStashClient,
    name: String,
}

impl Queue {
    pub fn new(client: QStashClient, name: impl Into<String>) -> Self {
        Self {
            client,
            name: name.into(),
        }
    }

    pub fn builder(&self) -> QueueBuilder {
        QueueBuilder::new(self.client.clone(), &self.name)
    }

    pub fn message(&self) -> MessageBuilder {
        MessageBuilder::new(self.client.clone()).queue(&self.name)
    }

    pub async fn enqueue_json<T: Serialize>(
        &self,
        destination: &Destination,
        body: &T,
    ) -> Result<PublishResponse> {
        self.message()
            .destination(destination.clone())
            .json_body(body)
            .enqueue()
            .await
    }

    pub async fn enqueue_text(
        &self,
        destination: &Destination,
        body: &str,
    ) -> Result<PublishResponse> {
        self.message()
            .destination(destination.clone())
            .text_body(body)
            .enqueue()
            .await
    }

    pub async fn pause(&self) -> Result<()> {
        self.client
            .request::<serde_json::Value>(
                reqwest::Method::POST,
                &format!("queues/{}/pause", self.name),
            )
            .await?;
        Ok(())
    }

    pub async fn resume(&self) -> Result<()> {
        self.client
            .request::<serde_json::Value>(
                reqwest::Method::POST,
                &format!("queues/{}/resume", self.name),
            )
            .await?;
        Ok(())
    }

    pub async fn get(&self) -> Result<QueueInfo> {
        self.client
            .request(reqwest::Method::GET, &format!("queues/{}", self.name))
            .await
    }

    pub async fn stats(&self) -> Result<QueueStats> {
        self.client
            .request(reqwest::Method::GET, &format!("queues/{}/stats", self.name))
            .await
    }

    pub async fn delete(&self) -> Result<()> {
        self.client
            .request::<serde_json::Value>(reqwest::Method::DELETE, &format!("queues/{}", self.name))
            .await?;
        Ok(())
    }

    pub async fn purge(&self) -> Result<()> {
        self.client
            .request::<serde_json::Value>(
                reqwest::Method::DELETE,
                &format!("queues/{}/messages", self.name),
            )
            .await?;
        Ok(())
    }

    pub async fn update_parallelism(&self, parallelism: u32) -> Result<()> {
        #[derive(Serialize)]
        struct UpdateRequest {
            parallelism: u32,
        }

        let request = UpdateRequest { parallelism };

        self.client
            .request_with_body::<_, serde_json::Value>(
                reqwest::Method::PATCH,
                &format!("queues/{}", self.name),
                &request,
            )
            .await?;
        Ok(())
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Debug, Clone)]
pub struct QueueBuilder {
    client: QStashClient,
    name: String,
    parallelism: Option<u32>,
}

impl QueueBuilder {
    pub fn new(client: QStashClient, name: &str) -> Self {
        Self {
            client,
            name: name.to_string(),
            parallelism: None,
        }
    }

    pub fn parallelism(mut self, parallelism: u32) -> Self {
        self.parallelism = Some(parallelism);
        self
    }

    pub async fn create(self) -> Result<Queue> {
        #[derive(Serialize)]
        struct CreateQueueRequest {
            #[serde(skip_serializing_if = "Option::is_none")]
            parallelism: Option<u32>,
        }

        let request = CreateQueueRequest {
            parallelism: self.parallelism,
        };

        self.client
            .request_with_body::<_, serde_json::Value>(
                reqwest::Method::POST,
                &format!("queues/{}", self.name),
                &request,
            )
            .await?;

        Ok(Queue::new(self.client, self.name))
    }

    pub async fn create_or_update(self) -> Result<Queue> {
        let queue = Queue::new(self.client.clone(), &self.name);

        match queue.get().await {
            Ok(_) => {
                if let Some(parallelism) = self.parallelism {
                    queue.update_parallelism(parallelism).await?;
                }
                Ok(queue)
            }
            Err(_) => self.create().await,
        }
    }
}

#[derive(Debug, Clone)]
pub struct QueueManager {
    client: QStashClient,
}

impl QueueManager {
    pub fn new(client: QStashClient) -> Self {
        Self { client }
    }

    pub fn queue(&self, name: impl Into<String>) -> Queue {
        Queue::new(self.client.clone(), name)
    }

    pub fn builder(&self, name: impl Into<String>) -> QueueBuilder {
        QueueBuilder::new(self.client.clone(), &name.into())
    }

    pub async fn list(&self) -> Result<Vec<QueueInfo>> {
        self.client.request(reqwest::Method::GET, "queues").await
    }

    pub async fn list_with_stats(&self) -> Result<Vec<QueueStats>> {
        self.client
            .request(reqwest::Method::GET, "queues?stats=true")
            .await
    }

    pub async fn create(&self, name: impl Into<String>, parallelism: Option<u32>) -> Result<Queue> {
        let mut builder = self.builder(name);
        if let Some(p) = parallelism {
            builder = builder.parallelism(p);
        }
        builder.create().await
    }

    pub async fn get(&self, name: &str) -> Result<Queue> {
        let queue = self.queue(name);
        queue.get().await?;
        Ok(queue)
    }

    pub async fn delete(&self, name: &str) -> Result<()> {
        self.queue(name).delete().await
    }

    pub async fn pause(&self, name: &str) -> Result<()> {
        self.queue(name).pause().await
    }

    pub async fn resume(&self, name: &str) -> Result<()> {
        self.queue(name).resume().await
    }

    pub async fn purge(&self, name: &str) -> Result<()> {
        self.queue(name).purge().await
    }

    pub async fn exists(&self, name: &str) -> bool {
        self.queue(name).get().await.is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_queue_creation() {
        let client = QStashClient::new("test");
        let queue = Queue::new(client, "test-queue");
        assert_eq!(queue.name(), "test-queue");
    }

    #[test]
    fn test_queue_builder() {
        let client = QStashClient::new("test");
        let builder = QueueBuilder::new(client, "test-queue").parallelism(5);

        assert_eq!(builder.name, "test-queue");
        assert_eq!(builder.parallelism, Some(5));
    }

    #[test]
    fn test_queue_manager() {
        let client = QStashClient::new("test");
        let manager = QueueManager::new(client);
        let queue = manager.queue("test");
        assert_eq!(queue.name(), "test");
    }
}
