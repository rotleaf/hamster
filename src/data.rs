use serde::Deserialize;

pub struct DocData {
    pub uid: String,
    pub name: String,
    pub email: String,
}
#[derive(Debug, Deserialize)]
pub struct PayoutPreviewResponse {
    pub status: bool,
    #[serde(rename = "toAmount")]
    pub to: f32,
    pub symbol: String,
    #[serde(rename = "docId")]
    pub doc_id: String,
    #[serde(rename = "walletAddress")]
    pub address: String,
}

#[derive(Debug, Deserialize)]
pub struct ApiResponse {
    pub status: bool,
    pub message: String,
}

// game play
#[derive(Debug)]
pub struct PlayEvent {
    // play to earn
    pub name: String,
    pub timer_name: String,
    pub token: String,
}

// end game play

#[derive(Debug, Deserialize)]
pub struct UserResponse {
    pub fields: UserFields,
}

#[derive(Debug, Deserialize)]
pub struct UserFields {
    pub name: SV,
    pub email: SV,
    pub points: IV,
    pub level: IV, // used to play normal games
    #[serde(default)]
    pub timer1: Option<TV>,
    #[serde(default)]
    pub timer2: Option<TV>,
    #[serde(default)]
    pub timer3: Option<TV>,
    #[serde(default)]
    pub timer4: Option<TV>,
    //pub timer5: TV,
    #[serde(default)]
    pub timer6: Option<TV>,
    #[serde(default)]
    pub timer7: Option<TV>,
    #[serde(default)]
    pub timer8: Option<TV>,
    #[serde(default)]
    pub timer9: Option<TV>,
    #[serde(default)]
    pub timer10: Option<TV>,
    pub status: BV,
    pub message: SV,
    #[serde(default, rename = "BSC")]
    pub bsc: Option<SV>,
}

// stringValue
#[derive(Debug, Deserialize)]
pub struct SV {
    #[serde(rename = "stringValue")]
    pub val: String,
}

// integerValue
#[derive(Debug, Deserialize)]
pub struct IV {
    #[serde(rename = "integerValue")]
    pub val: String,
}

// booleanValue
#[derive(Debug, Deserialize)]
pub struct BV {
    #[serde(rename = "booleanValue")]
    pub val: bool,
}

// timestamp value
#[derive(Debug, Deserialize, Clone)]
pub struct TV {
    #[serde(rename = "timestampValue")]
    pub val: String,
}
