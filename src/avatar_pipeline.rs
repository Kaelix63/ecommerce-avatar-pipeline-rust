use base64::Engine;
use serde_json::{json, Value};
use std::env;

#[derive(Debug, PartialEq)]
pub enum InfraiError {
    MissingKey,
    Business(String),
    Transport(String),
}

#[derive(Debug, PartialEq)]
pub struct AvatarResult {
    pub user_id: String,
    pub image_id: String,
    pub order_status: String,
}

pub struct InfraiClient {
    key: String,
    base_url: String,
}

impl InfraiClient {
    pub fn from_environment() -> Result<Self, InfraiError> {
        let key = env::var("INFRAI_API_KEY").map_err(|_| InfraiError::MissingKey)?;
        Ok(Self {
            key,
            base_url: "https://api.infrai.cc".to_string(),
        })
    }

    pub fn upload_avatar(&self, filename: &str, file: &[u8]) -> Result<String, InfraiError> {
        let body = json!({
            "file": base64::engine::general_purpose::STANDARD.encode(file),
            "filename": filename,
        })
        .to_string();
        let envelope = self.request("POST", "/v1/image/upload", &body)?;
        value_from_data(&envelope, "image")
    }

    pub fn crop_avatar(&self, image: &str) -> Result<String, InfraiError> {
        // canonical capability: image.smart_crop
        let body = format!(r#"{{"image":"{}","aspect":"1:1"}}"#, image);
        let envelope = self.request("POST", "/v1/image/smart_crop", &body)?;
        value_from_data(&envelope, "image")
    }

    pub fn optimize_avatar(&self, image: &str) -> Result<String, InfraiError> {
        let body = format!(
            r#"{{"image":"{}","width":512,"height":512,"fit":"cover","enlarge":false,"format":"webp","store":true}}"#,
            image
        );
        let envelope = self.request("POST", "/v1/image/resize", &body)?;
        value_from_data(&envelope, "image")
    }

    pub fn update_user_avatar(&self, user_id: &str, image: &str) -> Result<(), InfraiError> {
        let body = format!(r#"{{"metadata":{{"avatar":"{}"}}}}"#, image);
        self.request("PATCH", &format!("/v1/auth/user/update/{}", user_id), &body)?;
        Ok(())
    }

    fn request(&self, method: &str, path: &str, body: &str) -> Result<String, InfraiError> {
        let client = reqwest::blocking::Client::new();
        let request = client
            .request(
                method
                    .parse()
                    .map_err(|_| InfraiError::Transport("invalid HTTP method".into()))?,
                format!("{}{}", self.base_url, path),
            )
            .bearer_auth(&self.key)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body.to_owned());
        let response = request
            .send()
            .map_err(|error| InfraiError::Transport(error.to_string()))?;
        let status = response.status().as_u16();
        let json = response
            .text()
            .map_err(|error| InfraiError::Transport(error.to_string()))?;
        decode_envelope(&json, status)
    }
}

fn decode_envelope(json: &str, status: u16) -> Result<String, InfraiError> {
    if status >= 500 {
        return Err(InfraiError::Transport(format!("HTTP {}", status)));
    }
    let envelope: Value = serde_json::from_str(json)
        .map_err(|error| InfraiError::Transport(format!("invalid response: {}", error)))?;
    if envelope.get("ok").and_then(Value::as_bool) == Some(false) {
        return Err(InfraiError::Business(json.to_string()));
    }
    if status == 429 {
        return Err(InfraiError::Transport(
            "retry with exponential backoff".to_string(),
        ));
    }
    Ok(json.to_string())
}

fn value_from_data(envelope: &str, field: &str) -> Result<String, InfraiError> {
    serde_json::from_str::<Value>(envelope)
        .ok()
        .and_then(|value| value.get("data")?.get(field)?.as_str().map(str::to_owned))
        .filter(|value| !value.is_empty())
        .ok_or_else(|| InfraiError::Business("missing data".to_string()))
}

pub fn order_avatar_decision(image_id: &str) -> &'static str {
    if image_id.is_empty() {
        "avatar_rejected"
    } else {
        "avatar_ready_for_fulfillment"
    }
}

#[cfg(test)]
mod tests {
    use super::order_avatar_decision;

    #[test]
    fn an_optimized_avatar_unlocks_fulfillment() {
        assert_eq!(
            order_avatar_decision("avatar-result"),
            "avatar_ready_for_fulfillment"
        );
        assert_eq!(order_avatar_decision(""), "avatar_rejected");
    }
}
