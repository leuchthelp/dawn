use std::{str::FromStr, sync::LazyLock};

use anyhow::Result;
use strum::{Display, EnumIter, EnumString, VariantNames};

use crate::{
    origin::{Origin, TryIntoOrigin},
    third_party::zarrs_impl::ZarrStorages,
    variable::Providers,
};

pub mod zarrs_impl;

const ZARR_STORAGE_VARIANTS: LazyLock<Vec<String>> = LazyLock::new(|| {
    ZarrStorages::VARIANTS
        .iter()
        .map(|variant| variant.to_string())
        .collect()
});

#[derive(Debug, EnumIter, EnumString, Display, VariantNames)]
pub enum StorageRegistry {
    Zarr(ZarrStorages),
}

impl StorageRegistry {
    pub fn get_nested(&self) -> Vec<String> {
        match self {
            StorageRegistry::Zarr(_) => ZARR_STORAGE_VARIANTS.clone(),
        }
    }
    pub fn select_nested(&self, inner: &String, provider: Providers) -> Result<Origin> {
        match self {
            StorageRegistry::Zarr(_) => ZarrStorages::from_str(inner)?.try_into_origin(provider),
        }
    }
}
