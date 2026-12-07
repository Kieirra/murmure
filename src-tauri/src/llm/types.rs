use serde::{Deserialize, Serialize};
use std::fmt;

/// Wrapper that redacts sensitive values in Debug/Display output
/// to prevent accidental leaking in logs.
#[derive(Clone, Default, Deserialize)]
#[serde(transparent)]
pub struct SecretString(String);

impl SecretString {
    pub fn new(value: String) -> Self {
        Self(value)
    }

    pub fn expose(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

impl fmt::Display for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum LLMProvider {
    #[default]
    Local,
    Remote,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct LLMConnectSettings {
    pub url: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub model: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub prompt: String,
    pub modes: Vec<LLMMode>,
    pub active_mode_index: usize,
    pub onboarding_completed: bool,
    pub enabled: bool,
    #[serde(default)]
    pub remote_url: String,
    #[serde(default)]
    pub remote_privacy_acknowledged: bool,
    /// Sent as `reasoning_effort` to the remote server. Empty means the field is omitted.
    #[serde(default)]
    pub remote_reasoning_effort: String,
    pub command: LLMCommandSettings,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct LLMCommandSettings {
    pub provider: LLMProvider,
    pub model: String,
    pub enabled: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LLMMode {
    pub name: String,
    pub prompt: String,
    pub model: String,
    #[serde(default)]
    pub provider: LLMProvider,
    #[serde(default)]
    pub wake_word: String,
}

impl Default for LLMConnectSettings {
    fn default() -> Self {
        Self {
            url: "http://localhost:11434/api".to_string(),
            model: String::new(),
            prompt: String::new(),
            modes: Vec::new(),
            active_mode_index: 0,
            onboarding_completed: false,
            enabled: false,
            remote_url: String::new(),
            remote_privacy_acknowledged: false,
            remote_reasoning_effort: String::new(),
            command: LLMCommandSettings::default(),
        }
    }
}

impl LLMConnectSettings {
    pub fn is_enabled(&self) -> bool {
        self.onboarding_completed && self.enabled
    }

    pub fn mode_names(&self) -> Vec<String> {
        self.modes.iter().map(|mode| mode.name.clone()).collect()
    }
}

pub const API_INSTRUCTION_MAX_CHARS: usize = 4000;

const PROMPT_MODE_DISABLED_MESSAGE: &str =
    "Prompt Mode is disabled. Enable it in Extensions > Prompt Mode.";

#[derive(Debug, PartialEq)]
pub enum PromptSelectionError {
    Disabled,
    NotFound {
        name: String,
        available: Vec<String>,
    },
    NotConfigured {
        name: String,
    },
}

impl fmt::Display for PromptSelectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PromptSelectionError::Disabled => f.write_str(PROMPT_MODE_DISABLED_MESSAGE),
            PromptSelectionError::NotFound { name, .. } => {
                write!(f, "Prompt \"{}\" not found.", name)
            }
            PromptSelectionError::NotConfigured { name } => {
                write!(f, "Prompt \"{}\" has no prompt text or no model.", name)
            }
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum CustomPromptError {
    TooLong,
    Disabled,
    RemoteNotConfigured,
}

impl fmt::Display for CustomPromptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CustomPromptError::TooLong => write!(
                f,
                "The instruction is longer than {} characters.",
                API_INSTRUCTION_MAX_CHARS
            ),
            CustomPromptError::Disabled => f.write_str(PROMPT_MODE_DISABLED_MESSAGE),
            CustomPromptError::RemoteNotConfigured => f.write_str(
                "The remote server is not configured. Set it up in Extensions > Prompt Mode.",
            ),
        }
    }
}

pub enum ApiLlmRequest {
    Custom {
        provider: LLMProvider,
        model: String,
        instruction: String,
    },
    SavedPrompt {
        name: String,
    },
}

pub struct ApiLlmTranscription {
    pub transcription: String,
    pub outcome: Result<String, String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OllamaGenerateRequest {
    pub model: String,
    pub prompt: String,
    pub stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<OllamaOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    pub think: bool,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OllamaOptions {
    pub temperature: f32,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OllamaGenerateResponse {
    pub response: String,
    pub done: bool,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OllamaTagsResponse {
    pub models: Vec<OllamaModel>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OllamaModel {
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OllamaPullRequest {
    pub model: String,
    pub stream: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct OllamaPullResponse {
    pub status: String,
    pub digest: Option<String>,
    pub total: Option<u64>,
    pub completed: Option<u64>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OpenAIChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OpenAIChatRequest {
    pub model: String,
    pub messages: Vec<OpenAIChatMessage>,
    pub stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub think: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OpenAIChatResponse {
    pub choices: Vec<OpenAIChatChoice>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OpenAIChatChoice {
    pub message: OpenAIChatMessage,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OpenAIModelsResponse {
    pub data: Vec<OpenAIModelEntry>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpenAIModelEntry {
    pub id: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_load_old_settings_without_command() {
        let json = r#"{"url":"http://localhost:11434/api","modes":[{"name":"General","prompt":"p","model":"qwen3:8b","provider":"remote"}],"active_mode_index":0,"onboarding_completed":true}"#;
        let settings: LLMConnectSettings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.command.model, "");
        assert!(!settings.enabled);
        assert!(!settings.command.enabled);
        assert_eq!(settings.modes[0].model, "qwen3:8b");
        assert_eq!(settings.remote_reasoning_effort, "");
    }

    fn chat_request(reasoning_effort: Option<&str>) -> serde_json::Value {
        let request = OpenAIChatRequest {
            model: "m".to_string(),
            messages: Vec::new(),
            stream: false,
            think: None,
            reasoning_effort: reasoning_effort.map(str::to_string),
        };
        serde_json::to_value(request).unwrap()
    }

    #[test]
    fn should_omit_reasoning_effort_when_unset() {
        assert!(chat_request(None).get("reasoning_effort").is_none());
    }

    #[test]
    fn should_send_reasoning_effort_when_set() {
        assert_eq!(chat_request(Some("none"))["reasoning_effort"], "none");
    }
}
