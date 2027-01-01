use std::sync::Arc;

use anyhow::Result;
use strum::{Display, EnumIter, EnumString, VariantNames};
use zarrs::storage::{AsyncReadableListableStorage, AsyncReadableStorage};

use crate::{
    origin::{Origin, TryIntoOrigin},
    variable::Providers,
};

pub mod convert_traits;
pub mod dims_traits;
pub mod metadata_traits;
pub mod origin_traits;

#[derive(Debug, Default, EnumIter, EnumString, Display, VariantNames)]
pub enum ZarrStorages {
    #[default]
    AsyncReadableListable,
    AsyncReadable,
}

impl TryIntoOrigin for ZarrStorages {
    fn try_into_origin(self, provider: Providers) -> Result<Origin> {
        match self {
            ZarrStorages::AsyncReadable => {
                let origin: AsyncReadableStorage = provider.try_into()?;
                Ok(Arc::new(origin))
            }
            ZarrStorages::AsyncReadableListable => {
                let origin: AsyncReadableListableStorage = provider.try_into()?;
                Ok(Arc::new(origin))
            }
        }
    }
}
