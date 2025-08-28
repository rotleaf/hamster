use crate::{data::*, utils::*};
use colored::Colorize;

use ClicItemSymbol as CIS;
use ClicItemSymbolColor as CISC;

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
    //dbg!(&response);
    let _parse = serde_json::from_str::<PayoutPreviewResponse>(&response)?;
    let doc_id = _parse.doc_id;

    accept_quote(uid, symbol, token, &doc_id).await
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

    if _parse.status {
        clic_item("Withdrawal successful\n", CIS::Plus, CISC::Green)?;
    } else {
        clic_item(
            format!("Withdrawal failed\n{}", _parse.message.bright_black()),
            CIS::Warning,
            CISC::Red,
        )?;
    }
    Ok(())
}

pub async fn add_wallet(uid: &str, token: &str, address: &str) -> Ret<u32> {
    let url = format!("{FUNCTIONS_BASE}/addWalletAddress");
    let payload = serde_json::json!({
        "uid": uid,
        "app": "Hamster",
        "authToken": token,
        "address": address,
        "network": "BSC"
    });

    let response = functions_post(&url, payload).await?;
    let _parse = serde_json::from_str::<ApiResponse>(&response)?;

    if _parse.status {
        Ok(1)
    } else {
        clic_item(
            format!("Server Error\n{}", _parse.message.bright_black()),
            CIS::Warning,
            CISC::Red,
        )?;
        Ok(0)
    }
}
