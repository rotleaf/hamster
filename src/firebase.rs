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
        //self.full_doc().await?;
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

    pub async fn edit_field<T: std::fmt::Display>(
        &self,
        field_name: &str,
        value: T,
        field_type: &str,
    ) -> Ret<()> {
        let value_str = value.to_string();

        let v_type = match field_type {
            "string" => "stringValue",
            "integer" => "integerValue",
            _ => return Err("Unknown field type".into()),
        };

        let payload = serde_json::json!({
            "fields": {
                field_name: {
                    v_type: value_str
                }
            }
        });

        let url = format!(
            "{}/{}?updateMask.fieldPaths={field_name}",
            self.base(),
            self.user_id
        );
        let resp = self.client.patch(&url, payload).await?;

        if resp.contains(&value_str) {
            log::info(format!(
                "{field_name} appears to be\n{}",
                value_str.bright_black()
            ))?;
        } else {
            log::info(format!(
                "{field_name} not updated\n{}",
                value_str.bright_black()
            ))?;
        }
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

    pub async fn full_doc(&self) -> Ret<()> {
        let payload = serde_json::json!({                                                                             "name": "projects/amar-apps-central/databases/(default)/documents/Hamster_Faucet/All_Collection/Users/qwQV6CV6SqTaDz9ExNrybdc7yam2",                    "fields": {                                                                   "dailyPlayCount": {
              "integerValue": "30"
            },
            "fcmToken": {
              "stringValue": "fBoy-3WZRXucTTVfQYV-0h:APA91bEdwaNNMb--sEtMpr0pZc2kZLWEe8uMP6HjiqqNVvPjSObizF-Ukvd7q2cpCBu5y5IIW07oKe-5ltDAG8Vp0gitknAzxYLftcSIfsFk9ZDqudJ4g9w"
            },
            "level": {
              "integerValue": "28"
            },
            "lastPayoutTime": {
              "timestampValue": "2025-08-24T04:33:54.189259Z"
            },
            "timer1": {
              "timestampValue": "2025-08-25T14:28:07.161757Z"
            },
            "normalCounter": {
              "integerValue": "30"
            },
            "timer4": {
              "timestampValue": "2025-08-25T13:45:41.204538Z"
            },
            "referredBy": {
              "stringValue": ""
            },
            "lastTaskAt": {
              "timestampValue": "2025-08-25T14:23:06.344Z"
            },
            "createdAt": {
              "timestampValue": "2025-08-25T04:33:54.189256Z"
            },
            "referralPoints": {
              "integerValue": "0"
            },
            "deviceId": {
              "stringValue": "1f0816c9-8179-69e0-95f7-15676e5cbdd5"
            },
            "version": {
              "stringValue": "1"
            },
            "rewsCount": {
              "integerValue": "1"
            },
            "points": {
              "integerValue": "1364729"
            },
            "profilePhoto": {
              "stringValue": "https://lh3.googleusercontent.com/a/ACg8ocKpYTqMN-hxwQXAuUknmCbSIGX4EMawzL_zVOBZ13ZgUevoVg=s96-c"
            },
            "taskCount": {
              "integerValue": "91"
            },
            "name": {
              "stringValue": "Lilian"
            },
            "referralCount": {
              "integerValue": "0"
            },
            "referralLink": {
              "stringValue": ""
            },
            "uid": {
              "stringValue": "qwQV6CV6SqTaDz9ExNrybdc7yam2"
            },
            "lastPlayDate": {
              "stringValue": "2025-08-25"
            },
            "timer6": {
              "timestampValue": "2025-08-25T13:46:09.377582Z"
            },
            "email": {
              "stringValue": "moraalillian866@gmail.com"
            },
            "newNotification": {
              "integerValue": "1"
            },
            "noOfReferralBonusCount": {
              "integerValue": "1"
            },
            "timer3": {
              "timestampValue": "2025-08-25T13:45:12.626201Z"
            },
            "lastLogin": {
              "timestampValue": "2025-08-25T04:33:54.189258Z"
            },
            "timer7": {
              "timestampValue": "2025-08-25T07:02:05.666Z"
            },
            "message": {
              "stringValue": ""
            },
            "spinnerCounter": {
              "integerValue": "1"
            },
            "country": {
              "stringValue": "India"
            },
            "referralBonusAmount": {
              "integerValue": "0"
            },
            "playToEarnCounter": {
              "integerValue": "60"
            },
            "dailyBonusTimer": {
              "timestampValue": "2025-08-25T04:33:54.189505Z"
            },
            "timer2": {
              "timestampValue": "2025-08-25T13:44:44.402389Z"
            },
            "status": {
              "booleanValue": true
            },
            "intsCount": {
              "integerValue": "84"
            }
          },
          "createTime": "2025-08-25T04:33:55.964367Z",
          "updateTime": "2025-08-25T14:24:52.973034Z"
        });

        let url = format!("{}/{}", self.base(), self.user_id);
        self.client.patch(&url, payload).await?;
        Ok(())
    }
}
