use std::{str::FromStr, sync::LazyLock};

use anyhow::Result;
use strum::{Display, EnumIter, EnumString, VariantNames};

use crate::{
    third_party::zarrs_impl::ZarrBackends,
    variable::{Origin, Providers},
};

pub mod addons;
pub mod convert;
pub mod dims;
pub mod metadata;
pub mod origin;
pub mod variable;

pub mod third_party;

#[derive(Debug, EnumIter, EnumString, Display, VariantNames)]
pub enum Backends {
    Zarr(ZarrBackends),
}

pub trait TryIntoOrigin {
    fn try_into_origin(self, provider: Providers) -> Result<Origin>;
}

pub const ZARR_BACKEND_VARIANTS: LazyLock<Vec<String>> = LazyLock::new(|| {
    ZarrBackends::VARIANTS
        .iter()
        .map(|variant| variant.to_string())
        .collect()
});

impl Backends {
    pub fn get_nested(&self) -> Result<Vec<String>> {
        match self {
            Backends::Zarr(_) => Ok(ZARR_BACKEND_VARIANTS.clone()),
        }
    }
    pub fn select_nested(&self, inner: &String, provider: Providers) -> Result<Origin> {
        match self {
            Backends::Zarr(_) => ZarrBackends::from_str(inner)?.try_into_origin(provider),
        }
    }
}
