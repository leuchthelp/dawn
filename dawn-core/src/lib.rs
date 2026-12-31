use anyhow::Result;
use strum::EnumIter;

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

#[derive(EnumIter)]
pub enum Backends {
    Zarr(ZarrBackends),
}

pub trait TryIntoOrigin {
    fn try_into_origin(self, provider: Providers) -> Result<Origin>;
}

impl TryIntoOrigin for Backends {
    fn try_into_origin(self, provider: Providers) -> Result<Origin> {
        match self {
            Backends::Zarr(backend) => backend.try_into_origin(provider),
        }
    }
}
