use std::time::Duration;

use reqwest::{StatusCode, header::RETRY_AFTER};
use serde::{Serialize, de::DeserializeOwned};

use crate::{Error, error::ApiError};

const BASE_URL: &str = "https://api.rawg.io/api";
const TIMEOUT: Duration = Duration::from_secs(30);

pub(crate) const NONE: &[(&str, &str)] = &[];

#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::Client,
    base_url: String,
    key: String,
    timeout: Duration,
}

impl Client {
    pub fn new(key: impl Into<String>) -> Self {
        Self::with_base_url(key, BASE_URL)
    }

    pub fn with_base_url(key: impl Into<String>, base_url: impl Into<String>) -> Self {
        Self {
            http: reqwest::Client::new(),
            base_url: base_url.into(),
            key: key.into(),
            timeout: TIMEOUT,
        }
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub(crate) async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &(impl Serialize + ?Sized),
    ) -> Result<T, Error> {
        let response = self
            .http
            .get(format!("{}{path}", self.base_url))
            .timeout(self.timeout)
            .query(&[("key", &self.key)])
            .query(query)
            .send()
            .await?;
        let status = response.status();

        if status == StatusCode::TOO_MANY_REQUESTS {
            let retry_after = response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse().ok())
                .map(Duration::from_secs);
            return Err(Error::RateLimited { retry_after });
        }

        let body = response.bytes().await?;

        if !status.is_success() {
            let message = serde_json::from_slice::<ApiError>(&body)
                .ok()
                .and_then(ApiError::message)
                .unwrap_or_default();
            return Err(Error::Api {
                status: status.as_u16(),
                message,
            });
        }

        serde_json::from_slice(&body).map_err(Error::Decode)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_targets_the_rawg_api() {
        let client = Client::new("key");

        assert_eq!(client.base_url, BASE_URL);
        assert_eq!(client.key, "key");
        assert_eq!(client.timeout, TIMEOUT);
    }
}
