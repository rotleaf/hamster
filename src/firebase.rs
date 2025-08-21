use crate::{Ret, data::*, firebase_agent::FireAgent};
use cliclack::log;
use colored::Colorize;

pub struct Firebase {
    user_id: String,
    client: FireAgent,
}

impl Firebase {
    pub fn new(user_id: &str, client: FireAgent) -> Self {
        Firebase {
            user_id: user_id.into(),
            client,
        }
    }

    fn api_ver(&self) -> &'static str {
        "https://firestore.googleapis.com/v1"
    }

    fn base(&self) -> String {
        format!(
            "{}/projects/amar-apps-central/databases/(default)/documents/Hamster_Faucet/All_Collection/Users",
            self.api_ver(),
        )
    }

    pub async fn user_data(&self) -> Ret<UserFields> {
        let data = self
            .client
            .get(&format!("{}/{}", self.base(), self.user_id))
            .await?;
        //println!("{data}");
        //std::process::exit(1);
        let parsed = serde_json::from_str::<UserResponse>(&data)?;
        Ok(parsed.fields)
    }

    pub async fn banned(&self) -> Ret<(bool, String)> {
        let data = self.user_data().await?;
        if !data.status.val {
            let message = data.message.val;
            Ok((true, message))
        } else {
            Ok((false, String::new()))
        }
    }

    pub async fn unban(&self) -> Ret<()> {
        let payload = serde_json::json!({
            "fields": {
                "status": {
                    "booleanValue": true
                },
                "message": {
                    "stringValue": ""
                }
            }
        });

        let url = format!(
            "{}/{}?updateMask.fieldPaths=status&updateMask.fieldPaths=message",
            self.base(),
            self.user_id
        );
        self.client.patch(&url, payload).await?;

        Ok(())
    }

    pub async fn update_timer(&self, timer_name: &String, stamp: &str) -> Ret<()> {
        let payload = serde_json::json!({
            "fields": {
                timer_name: {
                    "timestampValue": stamp
                }
            }
        });
        let url = format!(
            "{}/{}?updateMask.fieldPaths={timer_name}",
            self.base(),
            self.user_id
        );
        self.client.patch(&url, payload).await?;
        Ok(())
    }

    pub async fn update_level(&self, new_level: &str) -> Ret<()> {
        let url = format!(
            "{}/{}?updateMask.fieldPaths=level",
            self.base(),
            self.user_id
        );
        let payload = serde_json::json!({
            "fields": {
                "level": {
                    "integerValue": new_level
                }
            }
        });
        self.client.patch(&url, payload).await?;
        Ok(())
    }

    pub async fn update_country(&self, country: &str) -> Ret<()> {
        let url = format!(
            "{}/{}?updateMask.fieldPaths=country",
            self.base(),
            self.user_id
        );
        let payload = serde_json::json!({
            "fields": {
                "country": {
                    "stringValue": country
                }
            }
        });
        let resp = self.client.patch(&url, payload).await?;
        if resp.contains(country) {
            log::info(format!("Country changed to\n{}", country.bright_black()))?;
        }
        Ok(())
    }

    pub async fn fix_device(&self, dev_id: Option<String>) -> Ret<()> {
        let new_id = match &dev_id {
            Some(id) => id,
            None => &uuid::Uuid::new_v4().to_string(),
        };

        let payload = serde_json::json!({
            "fields": {
                "deviceId": {
                    "stringValue": new_id
                }
            }
        });

        let url = format!(
            "{}/{}?updateMask.fieldPaths=deviceId",
            self.base(),
            self.user_id
        );
        let resp = self.client.patch(&url, payload).await?;
        if resp.contains(new_id) {
            log::info(format!("Device ID changed to\n{}", new_id.bright_black()))?;
        }
        Ok(())
    }
}
