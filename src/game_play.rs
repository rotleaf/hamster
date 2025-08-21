use crate::Ret;
use crate::{data::*, utils::*};
use colored::Colorize;

use ClicItemSymbol as CIS;
use ClicItemSymbolColor as CISC;

pub async fn play_2_earn(token: &str, event: PlayEvent) -> Ret<()> {
    let payload = serde_json::json!({
        "app": "Hamster",
        "eventName": event.name,
        "timerTitle": event.timer_name,
        "timer": 5, // subject to change
        "authToken": token,
        "points": 0
    });
    let url = format!("{FUNCTIONS_BASE}/addPoints");
    let response = functions_post(&url, payload).await?;
    let parse = serde_json::from_str::<ApiResponse>(&response)?;
    if parse.status {
        clic_item(
            format!(
                "{}\n{} {}\n",
                "Success".green(),
                "🦆".bold().bright_black(),
                parse.message.bright_black()
            ),
            CIS::Plus,
            CISC::Green,
        )?;
    } else {
        clic_item(
            format!(
                "Error adding points\n{} {}",
                "🦆".bold().bright_black(),
                parse.message.bright_black()
            ),
            CIS::Triangle,
            CISC::Red,
        )?;
    }
    Ok(())
}

pub async fn normal_game(token: &str, event: &str) -> Ret<()> {
    let url = format!("{FUNCTIONS_BASE}/addNormalGamePoints");
    let payload = serde_json::json!({
        "app": "Hamster",
        "eventName": event,
        "authToken": token,
    });

    let response = functions_post(&url, payload).await?;
    let parse = serde_json::from_str::<ApiResponse>(&response)?;
    if parse.status {
        clic_item(
            format!(
                "{}\n{} {}\n",
                "Success".green(),
                "🦆".bold().bright_black(),
                parse.message.bright_black()
            ),
            CIS::Plus,
            CISC::Green,
        )?;
    } else {
        clic_item(
            format!(
                "Error adding points\n{} {}",
                "🦆".bold().bright_black(),
                parse.message.bright_black()
            ),
            CIS::Triangle,
            CISC::Red,
        )?;
    }
    Ok(())
}

pub async fn add_ad(token: &str) -> Ret<()> {
    let url = format!("{FUNCTIONS_BASE}/addAdsRecord");
    let payload = serde_json::json!({
        "ints": 1,
        "rews": 0,
        "app": "Hamster",
        "authToken": token
    });

    let response = functions_post(&url, payload).await?;
    let parse = serde_json::from_str::<ApiResponse>(&response)?;

    if parse.status {
        clic_item(
            format!(
                "{}\n{}: {}\n",
                "Success".green(),
                "🦆".bold().bright_black(),
                parse.message.bright_black()
            ),
            CIS::Plus,
            CISC::Green,
        )?;
    } else {
        clic_item(
            format!(
                "Error adding ads\n{}: {}\n",
                "🦆".bold().bright_black(),
                parse.message.bright_black()
            ),
            CIS::Triangle,
            CISC::Red,
        )?;
    }
    Ok(())
}
