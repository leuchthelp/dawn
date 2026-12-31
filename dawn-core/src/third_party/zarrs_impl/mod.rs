use std::sync::Arc;

use anyhow::Result;
use strum::{Display, EnumIter, EnumString, VariantNames};
use zarrs::storage::{AsyncReadableListableStorage, AsyncReadableStorage};

use crate::{
    TryIntoOrigin,
    variable::{Origin, Providers},
};

pub mod convert_traits;
pub mod dims_traits;
pub mod metadata_traits;
pub mod origin_traits;

#[derive(Debug, Default, EnumIter, EnumString, Display, VariantNames)]
pub enum ZarrBackends {
    #[default]
    AsyncReadableListable,
    AsyncReadable,
}

impl TryIntoOrigin for ZarrBackends {
    fn try_into_origin(self, provider: Providers) -> Result<Origin> {
        match self {
            ZarrBackends::AsyncReadable => {
                let origin: AsyncReadableStorage = provider.try_into()?;
                Ok(Arc::new(origin))
            }
            ZarrBackends::AsyncReadableListable => {
                let origin: AsyncReadableListableStorage = provider.try_into()?;
                Ok(Arc::new(origin))
            }
        }
    }
}
