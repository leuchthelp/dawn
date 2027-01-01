use std::{str::FromStr, sync::LazyLock};

use anyhow::Result;
use dawn_core::{origin::Origin, third_party::StorageRegistry, variable::Providers};
use strum::VariantNames;

const STORAGE_REGISTRY: LazyLock<Vec<String>> = LazyLock::new(|| {
    StorageRegistry::VARIANTS
        .iter()
        .map(|variant| variant.to_string())
        .collect()
});

pub struct StorageRegistryAPI {
    registry: LazyLock<Vec<String>>,
}

impl StorageRegistryAPI {
    pub fn new() -> Self {
        Self {
            registry: STORAGE_REGISTRY,
        }
    }
    pub fn get_storages(&self) -> Vec<String> {
        self.registry.clone()
    }
    pub fn select_storage(&self, storage: &String) -> Result<Storage> {
        Ok(StorageRegistry::from_str(storage)?.into())
    }
}

// #[flutter_rust_bridge::frb(mirror(Providers))]
// #[non_exhaustive]
// pub enum _Providers {
//     Bucket { bucket: String, root: String },
// }

// impl Into<Providers> for _Providers {
//     fn into(self) -> Providers {
//         match self {
//             _Providers::Bucket { bucket, root } => Providers::Bucket { bucket, root },
//         }
//     }
// }

#[derive(Debug)]
pub struct Storage {
    storage: StorageRegistry,
}

impl Storage {
    fn new(storage: StorageRegistry) -> Self {
        Self { storage }
    }
    pub fn get_nested(&self) -> Vec<String> {
        self.storage.get_nested()
    }
    pub fn select_nested(&self, inner: &String, provider: Providers) -> Result<Origin> {
        self.storage.select_nested(inner, provider)
    }
}

impl Into<Storage> for StorageRegistry {
    fn into(self) -> Storage {
        Storage::new(self)
    }
}
