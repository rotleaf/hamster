use crate::Ret;
use crate::utils::*;

#[derive(Debug, serde::Deserialize)]
pub struct AuthResponse {
    pub user_id: String,
    pub access_token: String,
}

pub async fn auth(refresh_token: &str) -> Ret<AuthResponse> {
    let payload = serde_json::json!({
        "grantType": "refresh_token",
        "refreshToken": refresh_token
    });

    let url = format!("https://securetoken.googleapis.com/v1/token?key={}", vty());
    let client = reqwest::Client::new();
    let response = client.post(url).json(&payload).send().await?.text().await?;

    Ok(serde_json::from_str::<AuthResponse>(&response)?)
}
