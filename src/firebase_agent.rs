use crate::Ret;
use reqwest::{
    Client, ClientBuilder,
    header::{AUTHORIZATION, HeaderMap, HeaderValue},
};
use std::time::Duration;

pub struct FireAgent {
    client: Client,
    //token: String,
}

impl FireAgent {
    pub fn new(token: &str) -> Self {
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {token}")).unwrap(),
        );
        FireAgent {
            client: ClientBuilder::new()
                .default_headers(headers)
                .timeout(Duration::from_secs(30))
                .build()
                .unwrap(),
        }
    }

    pub async fn post(&self, url: &str, body: serde_json::Value) -> Ret<String> {
        Ok(self
            .client
            .post(url)
            .json(&body)
            .send()
            .await?
            .text()
            .await?)
    }

    pub async fn patch(&self, url: &str, body: serde_json::Value) -> Ret<String> {
        Ok(self
            .client
            .patch(url)
            .json(&body)
            .send()
            .await?
            .text()
            .await?)
    }

    pub async fn get(&self, url: &str) -> Ret<String> {
        Ok(self.client.get(url).send().await?.text().await?)
    }
}
