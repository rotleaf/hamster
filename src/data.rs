use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct PayoutPreviewResponse {
    pub status: bool,
    #[serde(rename = "toAmount")]
    pub to: u32,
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
    pub timer1: TV,
    pub timer2: TV,
    pub timer3: TV,
    pub timer4: TV,
    //pub timer5: TV,
    pub timer6: TV,
    pub timer7: TV,
    pub timer8: TV,
    pub status: BV,
    pub message: SV,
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
#[derive(Debug, Deserialize)]
pub struct TV {
    #[serde(rename = "timestampValue")]
    pub val: String,
}
