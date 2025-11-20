use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub enum Model {
    #[serde(rename = "gpt-3.5-turbo")]
    GPT3_5Turbo,

    #[serde(rename = "gpt-4o-mini")]
    Gpt4oMini,

    #[serde(rename = "o3-mini")]
    O3Mini,
}
