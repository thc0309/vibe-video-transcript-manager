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
}

impl StubSecretStore {
    pub fn status(&self) -> ApiKeyStatus {
        ApiKeyStatus {
            openai_configured: self.openai_configured,
            gemini_configured: self.gemini_configured,
        }
    }
}

#[cfg(test)]
mod tests {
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
}
