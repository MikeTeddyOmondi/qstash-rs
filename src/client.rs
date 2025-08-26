use crate::{error::*, types::*};
use reqwest::{Client, Response};
use serde::de::DeserializeOwned;
use std::sync::Arc;

const BASE_URL: &str = "https://qstash.upstash.io/v2";

#[derive(Clone, Debug)]
pub struct QStashClient {
    client: Client,
    token: Arc<String>,
    base_url: String,
}

impl QStashClient {
    pub fn new(token: impl Into<String>) -> Self {
        Self::with_base_url(token, BASE_URL)
    }

    pub fn with_base_url(token: impl Into<String>, base_url: impl Into<String>) -> Self {
        Self {
            client: Client::new(),
            token: Arc::new(token.into()),
            base_url: base_url.into(),
        }
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub(crate) async fn request<T: DeserializeOwned>(
        &self,
        method: reqwest::Method,
        endpoint: &str,
    ) -> Result<T> {
        let url = format!("{}/{}", self.base_url, endpoint.trim_start_matches('/'));
        let response = self
            .client
            .request(method, &url)
            .bearer_auth(&*self.token)
            .send()
            .await?;

        self.handle_response(response).await
    }

    pub(crate) async fn request_with_body<B: serde::Serialize, T: DeserializeOwned>(
        &self,
        method: reqwest::Method,
        endpoint: &str,
        body: &B,
    ) -> Result<T> {
        let url = format!("{}/{}", self.base_url, endpoint.trim_start_matches('/'));
        let response = self
            .client
            .request(method, &url)
            .bearer_auth(&*self.token)
            .json(body)
            .send()
            .await?;

        self.handle_response(response).await
    }

    pub(crate) async fn request_with_headers<B: serde::Serialize, T: DeserializeOwned>(
        &self,
        method: reqwest::Method,
        endpoint: &str,
        body: Option<&B>,
        headers: Option<&Headers>,
    ) -> Result<T> {
        let url = format!("{}/{}", self.base_url, endpoint.trim_start_matches('/'));
        let mut request = self.client.request(method, &url).bearer_auth(&*self.token);

        if let Some(headers) = headers {
            for (key, value) in headers {
                request = request.header(key, value);
            }
        }

        if let Some(body) = body {
            request = request.json(body);
        }

        let response = request.send().await?;
        self.handle_response(response).await
    }

    async fn handle_response<T: DeserializeOwned>(&self, response: Response) -> Result<T> {
        let status = response.status();

        if status.is_success() {
            Ok(response.json().await?)
        } else {
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            Err(QStashError::Api {
                status: status.as_u16(),
                message: error_text,
            })
        }
    }

    pub async fn logs(&self) -> Result<LogsResponse> {
        self.request(reqwest::Method::GET, "logs").await
    }

    pub async fn logs_with_cursor(&self, cursor: &str) -> Result<LogsResponse> {
        self.request(reqwest::Method::GET, &format!("logs?cursor={}", cursor))
            .await
    }
}
