use reqwest::{Client, Method};
use serde_json::{json, Value};

const BASE: &str = "https://discord.com/api/v10";
const V2_FLAG: u64 = 32768;

#[derive(Clone)]
pub struct Api {
    client: Client,
    token: String,
}

impl Api {
    pub fn new(token: &str) -> Self {
        Self {
            client: Client::new(),
            token: token.to_string(),
        }
    }

    async fn call(&self, method: Method, path: &str, body: Value) -> Result<Value, String> {
        let response = self
            .client
            .request(method, format!("{BASE}{path}"))
            .header("Authorization", format!("Bot {}", self.token))
            .header("User-Agent", "DiscordBot (modulus, 0.1)")
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let status = response.status();
        let text = response.text().await.map_err(|e| e.to_string())?;

        if !status.is_success() {
            return Err(format!("{status}: {text}"));
        }

        Ok(serde_json::from_str(&text).unwrap_or(Value::Null))
    }

    pub async fn send_v2(&self, channel_id: u64, components: Vec<Value>) -> Result<u64, String> {
        let body = json!({ "flags": V2_FLAG, "components": components });
        let value = self
            .call(Method::POST, &format!("/channels/{channel_id}/messages"), body)
            .await?;

        value["id"]
            .as_str()
            .and_then(|id| id.parse().ok())
            .ok_or_else(|| "Missing message id in response".to_string())
    }

    pub async fn edit_v2(
        &self,
        channel_id: u64,
        message_id: u64,
        components: Vec<Value>,
    ) -> Result<(), String> {
        let body = json!({ "flags": V2_FLAG, "components": components });
        self.call(
            Method::PATCH,
            &format!("/channels/{channel_id}/messages/{message_id}"),
            body,
        )
        .await
        .map(|_| ())
    }
}
