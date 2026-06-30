use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretProvider {
    Openai,
    Gemini,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiKeyUpdate {
    pub provider: SecretProvider,
    pub secret: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ApiKeyStatus {
    pub openai_configured: bool,
    pub gemini_configured: bool,
}

pub trait SecretStore {
    fn save_api_key(&mut self, update: ApiKeyUpdate);
    fn load_api_key(&self, provider: SecretProvider) -> Option<String>;
}

#[derive(Debug, Default)]
pub struct StubSecretStore {
    openai_configured: bool,
    gemini_configured: bool,
}

impl SecretStore for StubSecretStore {
    fn save_api_key(&mut self, update: ApiKeyUpdate) {
        // Documented T06 stub: accept key updates without persisting key material
        // until the OS keychain vs Stronghold decision is finalized.
        if update.secret.trim().is_empty() {
            return;
        }

        match update.provider {
            SecretProvider::Openai => self.openai_configured = true,
            SecretProvider::Gemini => self.gemini_configured = true,
        }
    }

    fn load_api_key(&self, _provider: SecretProvider) -> Option<String> {
        None
    }
}

impl StubSecretStore {
    pub fn status(&self) -> ApiKeyStatus {
        ApiKeyStatus {
            openai_configured: self.openai_configured,
            gemini_configured: self.gemini_configured,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct SecretFile {
    openai: Option<String>,
    gemini: Option<String>,
}

pub struct FileSecretStore {
    path: std::path::PathBuf,
    secrets: SecretFile,
}

impl FileSecretStore {
    pub fn from_path(path: impl AsRef<Path>) -> Self {
        let path = path.as_ref().to_path_buf();
        let secrets = fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default();

        Self { path, secrets }
    }

    fn persist(&self) {
        if let Some(parent) = self.path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(raw) = serde_json::to_string_pretty(&self.secrets) {
            let _ = fs::write(&self.path, raw);
        }
    }

    pub fn status(&self) -> ApiKeyStatus {
        ApiKeyStatus {
            openai_configured: self
                .secrets
                .openai
                .as_deref()
                .is_some_and(|value| !value.trim().is_empty()),
            gemini_configured: self
                .secrets
                .gemini
                .as_deref()
                .is_some_and(|value| !value.trim().is_empty()),
        }
    }
}

impl SecretStore for FileSecretStore {
    fn save_api_key(&mut self, update: ApiKeyUpdate) {
        if update.secret.trim().is_empty() {
            return;
        }

        match update.provider {
            SecretProvider::Openai => self.secrets.openai = Some(update.secret),
            SecretProvider::Gemini => self.secrets.gemini = Some(update.secret),
        }

        self.persist();
    }

    fn load_api_key(&self, provider: SecretProvider) -> Option<String> {
        match provider {
            SecretProvider::Openai => self.secrets.openai.clone(),
            SecretProvider::Gemini => self.secrets.gemini.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    #[test]
    fn stub_secret_store_tracks_status_without_exposing_secret() {
        let mut store = StubSecretStore::default();

        store.save_api_key(ApiKeyUpdate {
            provider: SecretProvider::Openai,
            secret: "sk-test-secret".to_string(),
        });

        assert_eq!(
            store.status(),
            ApiKeyStatus {
                openai_configured: true,
                gemini_configured: false
            }
        );
        assert!(!format!("{:?}", store).contains("sk-test-secret"));
    }

    #[test]
    fn stub_secret_store_ignores_empty_keys() {
        let mut store = StubSecretStore::default();

        store.save_api_key(ApiKeyUpdate {
            provider: SecretProvider::Gemini,
            secret: "  ".to_string(),
        });

        assert_eq!(
            store.status(),
            ApiKeyStatus {
                openai_configured: false,
                gemini_configured: false
            }
        );
    }

    #[test]
    fn file_secret_store_persists_and_reloads_api_key() {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "vibe-video-transcript-manager-secrets-{suffix}.json"
        ));

        let mut store = FileSecretStore::from_path(&path);
        store.save_api_key(ApiKeyUpdate {
            provider: SecretProvider::Openai,
            secret: "sk-test".to_string(),
        });

        let reloaded = FileSecretStore::from_path(&path);
        assert_eq!(
            reloaded.load_api_key(SecretProvider::Openai).as_deref(),
            Some("sk-test")
        );
        assert!(reloaded.status().openai_configured);

        std::fs::remove_file(path).expect("remove temp secret file");
    }
}
