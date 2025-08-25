use crate::{data::*, utils::*};

pub async fn request_preview(uid: &str, token: &str, symbol: &str) -> Ret<()> {
    let url = format!("{FUNCTIONS_BASE}/requestPayoutPreview");
    let payload = serde_json::json!({
        "app": "Hamster",
        "authToken": token,
        "uid": uid,
        "symbol": symbol,
        "version": 1045.0, // subject to change
    });

    let response = functions_post(&url, payload).await?;
    let _parse = serde_json::from_str::<PayoutPreviewResponse>(&response)?;
    Ok(())
}

pub async fn accept_quote(uid: &str, symbol: &str, token: &str, request_id: &str) -> Ret<()> {
    let url = format!("{FUNCTIONS_BASE}/acceptPayoutQuote");
    let payload = serde_json::json!({
        "app": "Hamster",
        "uid": uid,
        "symbol": symbol,
        "authToken": token,
        "requestId": request_id
    });
    let response = functions_post(&url, payload).await?;
    let _parse = serde_json::from_str::<ApiResponse>(&response)?;
    Ok(())
}
