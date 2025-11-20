use crate::{models::model::Model, services::OpenAiServices};
use anyhow::Result;
use serde_json::json;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct OpenAIResponse {
    pub background: bool,
    pub billing: Billing,
    pub created_at: u64,
    pub error: Option<serde_json::Value>,
    pub id: String,
    pub incomplete_details: Option<serde_json::Value>,
    pub instructions: Option<serde_json::Value>,
    pub max_output_tokens: Option<u64>,
    pub max_tool_calls: Option<u64>,
    pub metadata: serde_json::Value,
    pub model: String,
    pub object: String,
    pub output: Vec<OutputItem>,
    pub parallel_tool_calls: bool,
    pub previous_response_id: Option<String>,
    pub prompt_cache_key: Option<String>,
    pub prompt_cache_retention: Option<u64>,
    pub reasoning: Reasoning,
    pub safety_identifier: Option<String>,
    pub service_tier: String,
    pub status: String,
    pub store: bool,
    pub temperature: f32,
    pub text: TextInfo,
    pub tool_choice: String,
    pub tools: Vec<serde_json::Value>,
    pub top_logprobs: u32,
    pub top_p: f32,
    pub truncation: String,
    pub usage: Usage,
    pub user: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Billing {
    pub payer: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Reasoning {
    pub effort: Option<String>,
    pub summary: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TextInfo {
    pub format: TextFormat,
    pub verbosity: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TextFormat {
    #[serde(rename = "type")]
    pub type_field: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Usage {
    pub input_tokens: u64,
    pub input_tokens_details: InputTokensDetails,
    pub output_tokens: u64,
    pub output_tokens_details: OutputTokensDetails,
    pub total_tokens: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InputTokensDetails {
    pub cached_tokens: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OutputTokensDetails {
    pub reasoning_tokens: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OutputItem {
    pub content: Vec<ContentItem>,
    pub id: String,
    pub role: String,
    pub status: String,
    #[serde(rename = "type")]
    pub type_field: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ContentItem {
    pub annotations: Vec<serde_json::Value>,
    pub logprobs: Vec<serde_json::Value>,
    pub text: String,
    #[serde(rename = "type")]
    pub type_field: String,
}

impl OpenAiServices {
    pub async fn message(&self, model: Model, input: &str) -> Result<OpenAIResponse> {
        let body = json!({
          "model": model,
          "input": input
        });

        let response = self
            .client
            .post_async_json("responses", body.to_string())
            .await?;

        let json: OpenAIResponse = serde_json::from_value(response)?;

        Ok(json)
    }
}
