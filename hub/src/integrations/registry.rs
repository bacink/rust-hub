//! Registry adapter yang memetakan `adapters.key` ke implementasi `IntegrationAdapter`.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use crate::integrations::adapter::IntegrationAdapter;
use crate::models::integration::Integration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    DuplicateAdapter(String),
    UnknownAdapter(String),
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateAdapter(key) => {
                write!(f, "adapter dengan key `{key}` sudah terdaftar")
            }
            Self::UnknownAdapter(key) => {
                write!(f, "adapter dengan key `{key}` belum terdaftar")
            }
        }
    }
}

impl std::error::Error for RegistryError {}

#[derive(Clone, Default)]
pub struct AdapterRegistry {
    adapters: HashMap<&'static str, Arc<dyn IntegrationAdapter>>,
}

impl fmt::Debug for AdapterRegistry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdapterRegistry")
            .field("keys", &self.keys())
            .finish()
    }
}

impl AdapterRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(
        &mut self,
        adapter: Arc<dyn IntegrationAdapter>,
    ) -> Result<&mut Self, RegistryError> {
        let key = adapter.key();
        if self.adapters.contains_key(key) {
            return Err(RegistryError::DuplicateAdapter(key.to_owned()));
        }
        self.adapters.insert(key, adapter);
        Ok(self)
    }

    pub fn get(&self, key: &str) -> Result<Arc<dyn IntegrationAdapter>, RegistryError> {
        self.adapters
            .get(key)
            .cloned()
            .ok_or_else(|| RegistryError::UnknownAdapter(key.to_owned()))
    }

    pub fn resolve_for(
        &self,
        integration: &Integration,
    ) -> Result<Arc<dyn IntegrationAdapter>, RegistryError> {
        self.get(&integration.adapter_key)
    }

    #[must_use]
    pub fn keys(&self) -> Vec<&'static str> {
        let mut keys: Vec<&'static str> = self.adapters.keys().copied().collect();
        keys.sort_unstable();
        keys
    }

    #[must_use]
    pub fn contains(&self, key: &str) -> bool {
        self.adapters.contains_key(key)
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.adapters.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.adapters.is_empty()
    }
}
