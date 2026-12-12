use std::collections::HashMap;

use anyhow::{Result, anyhow};
use async_trait::async_trait;
use zarrs::{
    array::Array,
    storage::{
        AsyncReadableListableStorage, AsyncReadableListableStorageTraits, AsyncReadableStorage,
        AsyncReadableStorageTraits,
    },
};

use crate::{dims::Dims, storage::StorageTrait};

pub struct MetaData {
    pub dims: Dims,
}

#[async_trait]
pub trait MetaDataTrait {
    type Storage: StorageTrait;

    async fn get_metadata(&self, storage: Self::Storage) -> Result<MetaData>;
}

#[async_trait]
impl MetaDataTrait for Array<dyn AsyncReadableStorageTraits> {
    type Storage = AsyncReadableStorage;

    async fn get_metadata(&self, storage: Self::Storage) -> Result<MetaData> {
        let dim_names = self.dimension_names();

        let names = match dim_names {
            Some(names) => names,
            None => return Err(anyhow!("No dims found")),
        };

        let mut dims: HashMap<String, Array<dyn AsyncReadableStorageTraits>> = HashMap::default();
        while let Some(Some(name)) = names.iter().next() {
            let array = Array::async_open(storage.clone(), &name).await?.to_v3()?;
            dims.insert(name.to_string(), array);
        }

        Ok(MetaData { dims: Dims::new() })
    }
}

#[async_trait]
impl MetaDataTrait for Array<dyn AsyncReadableListableStorageTraits> {
    type Storage = AsyncReadableListableStorage;

    async fn get_metadata(&self, storage: Self::Storage) -> Result<MetaData> {
        let dim_names = self.dimension_names();

        let names = match dim_names {
            Some(names) => names,
            None => return Err(anyhow!("No dims found")),
        };

        let mut dims: HashMap<String, Array<dyn AsyncReadableListableStorageTraits>> =
            HashMap::default();
        while let Some(Some(name)) = names.iter().next() {
            let array = Array::async_open(storage.clone(), &name).await?.to_v3()?;
            dims.insert(name.to_string(), array);
        }

        Ok(MetaData { dims: Dims::new() })
    }
}
