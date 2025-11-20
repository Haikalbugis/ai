use client::client::ApiClient;
mod message;

pub struct OpenAiServices {
    client: ApiClient,
}

impl OpenAiServices {
    pub fn new(key: &str) -> Self {
        let client = ApiClient::new("https://api.openai.com/v1/".to_string()).unwrap();
        client.set_header("Content-Type", "application/json");
        client.set_header("authorization", &format!("Bearer {}", key));

        Self { client }
    }
}
