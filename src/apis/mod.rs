use std::error;
use std::fmt;

#[derive(Debug, Clone)]
pub struct ResponseContent<T> {
    pub status: reqwest::StatusCode,
    pub content: String,
    pub entity: Option<T>,
}

#[derive(Debug)]
pub enum Error<T> {
    Reqwest(reqwest::Error),
    Serde(serde_json::Error),
    Io(std::io::Error),
    ResponseError(ResponseContent<T>),
}

impl <T> fmt::Display for Error<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (module, e) = match self {
            Error::Reqwest(e) => ("reqwest", e.to_string()),
            Error::Serde(e) => ("serde", e.to_string()),
            Error::Io(e) => ("IO", e.to_string()),
            Error::ResponseError(e) => ("response", match response_message(&e.content) {
                Some(message) => format!("status code {}: {}", e.status, message),
                None => format!("status code {}", e.status),
            }),
        };
        write!(f, "error in {}: {}", module, e)
    }
}

/// The API's `message` when the body is JSON with one, else the body, cut to a readable length.
fn response_message(content: &str) -> Option<String> {
    const MAX_CHARS: usize = 300;
    let message = serde_json::from_str::<serde_json::Value>(content)
        .ok()
        .and_then(|body| body.get("message").and_then(|m| m.as_str()).map(str::to_owned))
        .filter(|m| !m.trim().is_empty())
        .unwrap_or_else(|| content.to_owned());
    let message = message.trim();
    if message.is_empty() {
        return None;
    }
    if message.chars().count() <= MAX_CHARS {
        return Some(message.to_owned());
    }
    Some(format!("{}...", message.chars().take(MAX_CHARS).collect::<String>()))
}

impl <T: fmt::Debug> error::Error for Error<T> {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        Some(match self {
            Error::Reqwest(e) => e,
            Error::Serde(e) => e,
            Error::Io(e) => e,
            Error::ResponseError(_) => return None,
        })
    }
}

impl <T> From<reqwest::Error> for Error<T> {
    fn from(e: reqwest::Error) -> Self {
        Error::Reqwest(e)
    }
}

impl <T> From<serde_json::Error> for Error<T> {
    fn from(e: serde_json::Error) -> Self {
        Error::Serde(e)
    }
}

impl <T> From<std::io::Error> for Error<T> {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

pub fn urlencode<T: AsRef<str>>(s: T) -> String {
    ::url::form_urlencoded::byte_serialize(s.as_ref().as_bytes()).collect()
}

pub fn parse_deep_object(prefix: &str, value: &serde_json::Value) -> Vec<(String, String)> {
    if let serde_json::Value::Object(object) = value {
        let mut params = vec![];

        for (key, value) in object {
            match value {
                serde_json::Value::Object(_) => params.append(&mut parse_deep_object(
                    &format!("{}[{}]", prefix, key),
                    value,
                )),
                serde_json::Value::Array(array) => {
                    for (i, value) in array.iter().enumerate() {
                        params.append(&mut parse_deep_object(
                            &format!("{}[{}][{}]", prefix, key, i),
                            value,
                        ));
                    }
                },
                serde_json::Value::String(s) => params.push((format!("{}[{}]", prefix, key), s.clone())),
                _ => params.push((format!("{}[{}]", prefix, key), value.to_string())),
            }
        }

        return params;
    }

    unimplemented!("Only objects are supported with style=deepObject")
}

/// Internal use only
/// A content type supported by this client.
#[allow(dead_code)]
enum ContentType {
    Json,
    Text,
    Unsupported(String)
}

impl From<&str> for ContentType {
    fn from(content_type: &str) -> Self {
        if content_type.starts_with("application") && content_type.contains("json") {
            return Self::Json;
        } else if content_type.starts_with("text/plain") {
            return Self::Text;
        } else {
            return Self::Unsupported(content_type.to_string());
        }
    }
}

pub mod agents_api;
pub mod analytics_api;
pub mod analytics_dashboards_api;
pub mod custom_domains_api;
pub mod directories_api;
pub mod events_api;
pub mod integrations_contact_tools_api;
pub mod integrations_forms_api;
pub mod integrations_google_analytics_api;
pub mod integrations_retargeting_pixels_api;
pub mod integrations_slack_api;
pub mod link_jobs_api;
pub mod link_settings_api;
pub mod links_api;
pub mod media_api;
pub mod members_api;
pub mod page_theme_templates_api;
pub mod page_themes_api;
pub mod pricing_api;
pub mod qr_code_designs_api;
pub mod qr_code_templates_api;
pub mod tags_api;
pub mod visitors_api;
pub mod webhooks_api;
pub mod workflow_steps_api;
pub mod workspace_tokens_api;
pub mod workspaces_api;

pub mod configuration;
