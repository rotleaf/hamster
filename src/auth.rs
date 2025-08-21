use crate::Ret;

#[derive(Debug, serde::Deserialize)]
pub struct AuthResponse {
    pub user_id: String,
    pub access_token: String,
}

const XVTY: [u8; 39] = [
    0xea, 0xe2, 0xd1, 0xca, 0xf8, 0xd2, 0xef, 0xe7, 0xdc, 0xcf, 
    0xc4, 0xe2, 0xef, 0x9b, 0xc6, 0x9c, 0x9b, 0xea, 0xf2, 0x9b, 
    0xf2, 0x99, 0xce, 0xc7, 0xf2, 0xe7, 0xc4, 0xed, 0xf4, 0xc3, 
    0x9f, 0x92, 0xe7, 0xea, 0xe1, 0xdc, 0xf2, 0xce, 0x9f
];

fn vty() -> String {
    let key: Vec<u8> = XVTY.iter().map(|&b| b ^ 0xAB).collect();
    String::from_utf8(key).unwrap()
}

pub async fn auth(refresh_token: &str) -> Ret<AuthResponse> {
    let payload = serde_json::json!({
        "grantType": "refresh_token",
        "refreshToken": refresh_token
    });
    
    let url = format!(
        "https://securetoken.googleapis.com/v1/token?key={}",
        vty()
    );
    let client = reqwest::Client::new();
    let response = client.post(url).json(&payload).send().await?.text().await?;

    Ok(serde_json::from_str::<AuthResponse>(&response)?)
}
